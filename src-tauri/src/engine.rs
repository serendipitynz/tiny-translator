//! 翻訳エンジン (doc-1 §1): the llama-server child process that serves PLaMo 3 Translate.
//!
//! The engine is a child process so that ending it returns its memory to the OS (doc-1 §4.1), and
//! it is ended whenever nothing has used it for 自動解放までの時間 (doc-1 §4.5). Everything that
//! talks to it holds a [`Lease`] for as long as it does, so the release never cuts off a
//! translation, and asks for one through [`Engine::acquire`], which starts the engine again when it
//! has been released.
//!
//! Every start gets a new random API key, and the engine answers only requests that carry it
//! ([`Lease::api_key`]): it listens on 127.0.0.1, which a web page open in any browser on the same
//! machine can also reach.
//!
//! Nothing here knows about Tauri: what the process is ([`Spawn`]) and who hears about state
//! changes ([`Notify`]) are handed in, which is what lets the tests drive a stand-in process.

use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

/// 自動解放までの時間の既定値 (doc-1 §4.5).
pub const DEFAULT_IDLE_RELEASE: Duration = Duration::from_secs(10 * 60);

/// How long loading may take before the engine is given up on. TASK-1 measured 1.3–3.3 s for a
/// GGUF already in the page cache, and about 10 s for the first start after a download; this
/// leaves room for an 8B read from a slow disk without leaving a stuck process up indefinitely.
const LOAD_TIMEOUT: Duration = Duration::from_secs(180);

/// How many processes one start may spawn. The OS can keep a port it has just handed out by
/// [`free_port`] busy for a moment after it is released (seen on macOS as `EADDRINUSE` that clears
/// within 10 ms), and llama-server then exits at once; a fresh port almost always works.
const START_ATTEMPTS: u32 = 3;

const HEALTH_POLL: Duration = Duration::from_millis(100);
const HEALTH_TIMEOUT: Duration = Duration::from_millis(500);

/// How often a running engine is checked for having exited on its own, so a crash shows as 停止中
/// instead of a 待機中 that the next translation would find dead.
const EXIT_POLL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineState {
    /// 停止中
    Stopped,
    /// 読み込み中
    Loading,
    /// 待機中
    Ready,
}

impl EngineState {
    /// The name the screen receives (`src/lib/engine.ts`).
    pub fn as_str(self) -> &'static str {
        match self {
            EngineState::Stopped => "stopped",
            EngineState::Loading => "loading",
            EngineState::Ready => "ready",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub state: EngineState,
    /// Why the last start failed or the engine stopped on its own. Cleared once it is 待機中 again.
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcquireError {
    /// The engine could not be started or did not finish loading; the text is [`Status::error`].
    Failed(String),
    /// [`Engine::release`] stopped the engine this acquisition was waiting on.
    Released,
    ShuttingDown,
}

impl fmt::Display for AcquireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AcquireError::Failed(reason) => write!(f, "{reason}"),
            AcquireError::Released => write!(f, "the engine was released"),
            AcquireError::ShuttingDown => write!(f, "the app is shutting down"),
        }
    }
}

/// Starts the engine process listening on 127.0.0.1 at the given port, accepting only requests
/// that carry the given API key.
pub type Spawn = Box<dyn Fn(u16, &str) -> io::Result<Spawned> + Send + Sync>;

/// What [`Spawn`] started.
pub struct Spawned {
    pub child: Child,
    /// The name of the model the process loads, as the translations it makes record it
    /// ([`Lease::model`]).
    pub model: String,
}
/// Hears every change of [`Status`]. Called with the engine's lock held, so it must not call back
/// into the [`Engine`].
pub type Notify = Box<dyn Fn(&Status) + Send + Sync>;

pub struct Engine {
    shared: Arc<Shared>,
}

/// Proof that the engine is 待機中 and stays up: the release waits until every lease is dropped.
pub struct Lease {
    shared: Arc<Shared>,
    port: u16,
    api_key: String,
    model: String,
}

impl Lease {
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn api_key(&self) -> &str {
        &self.api_key
    }

    pub fn model(&self) -> &str {
        &self.model
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut inner = self.shared.lock();
        inner.leases -= 1;
        if inner.leases == 0 && inner.state == EngineState::Ready {
            if inner.release_pending {
                self.shared.stop(&mut inner, None);
                return;
            }
            if inner.reload_pending {
                self.shared.restart(&mut inner);
                return;
            }
            // 自動解放までの時間 counts from the end of the last translation (doc-1 §1).
            inner.idle_since = Some(Instant::now());
            self.shared.changed.notify_all();
        }
    }
}

struct Shared {
    inner: Mutex<Inner>,
    changed: Condvar,
    spawn: Spawn,
    notify: Notify,
    pid_file: Option<PathBuf>,
}

struct Inner {
    state: EngineState,
    error: Option<String>,
    process: Option<Running>,
    /// Bumped on every spawned process, so a loader thread that outlived its process can tell.
    generation: u64,
    /// Bumped on every start (which may spawn several processes), so [`Engine::acquire`] can tell
    /// whether 停止中 is the end of its own start.
    start_id: u64,
    leases: usize,
    idle_since: Option<Instant>,
    /// `None` is 自動解放までの時間 = 0, "never release".
    idle_release: Option<Duration>,
    /// Set by [`Engine::reload`] while a translation holds a lease: the engine starts again with
    /// the newly chosen model once the last lease is dropped.
    reload_pending: bool,
    /// Set by [`Engine::release`] while a translation holds a lease: the engine stops once the last
    /// lease is dropped.
    release_pending: bool,
    /// Bumped by every [`Engine::release`], so an [`Engine::acquire`] that was waiting then can
    /// tell that the engine was stopped on purpose and must not be started again for it.
    release_id: u64,
    shutting_down: bool,
    /// Whether the supervisor thread is still looping; it ends once it sees `shutting_down`, and
    /// [`Engine::resume`] starts another only when it has.
    supervising: bool,
}

struct Running {
    child: Child,
    port: u16,
    api_key: String,
    model: String,
}

impl Engine {
    /// `pid_file` records the running engine's PID so that the next launch can end a process an
    /// abnormal exit left behind ([`kill_leftover`]).
    pub fn new(spawn: Spawn, notify: Notify, pid_file: Option<PathBuf>) -> Engine {
        let shared = Arc::new(Shared {
            inner: Mutex::new(Inner {
                state: EngineState::Stopped,
                error: None,
                process: None,
                generation: 0,
                start_id: 0,
                leases: 0,
                idle_since: None,
                idle_release: Some(DEFAULT_IDLE_RELEASE),
                reload_pending: false,
                release_pending: false,
                release_id: 0,
                shutting_down: false,
                supervising: true,
            }),
            changed: Condvar::new(),
            spawn,
            notify,
            pid_file,
        });
        let supervisor = Arc::clone(&shared);
        thread::spawn(move || supervise(&supervisor));
        Engine { shared }
    }

    pub fn status(&self) -> Status {
        self.shared.lock().status()
    }

    /// Starts loading without waiting for it, unless the engine is already up or loading. A failed
    /// start is reported through [`Status::error`].
    pub fn start(&self) {
        let mut inner = self.shared.lock();
        // Asked to be up, so a release still waiting on a translation no longer applies.
        inner.release_pending = false;
        if inner.state == EngineState::Stopped && !inner.shutting_down {
            let _ = self.shared.start(&mut inner);
        }
    }

    /// Waits until the engine is 待機中, starting it if it is 停止中, and holds it there until the
    /// lease is dropped. Fails with [`AcquireError::Released`] when [`Engine::release`] stops the
    /// engine while this waits.
    pub fn acquire(&self) -> Result<Lease, AcquireError> {
        let mut inner = self.shared.lock();
        let mut started = None;
        let release_id = inner.release_id;
        loop {
            if inner.shutting_down {
                return Err(AcquireError::ShuttingDown);
            }
            match inner.state {
                EngineState::Ready => {
                    let running = inner.process.as_ref().expect("ready without a process");
                    let lease = Lease {
                        shared: Arc::clone(&self.shared),
                        port: running.port,
                        api_key: running.api_key.clone(),
                        model: running.model.clone(),
                    };
                    inner.leases += 1;
                    inner.idle_since = None;
                    return Ok(lease);
                }
                EngineState::Loading => {
                    inner = self.shared.wait(inner);
                }
                EngineState::Stopped => {
                    // Starting again would undo the release that closing the window asked for,
                    // for a translation that the close stopped too.
                    if inner.release_id != release_id {
                        return Err(AcquireError::Released);
                    }
                    // Our own start ended in 停止中: report it rather than retry forever. A start
                    // somebody else made since then (a newer start_id) is still worth waiting on.
                    if started == Some(inner.start_id) {
                        let reason = inner
                            .error
                            .clone()
                            .unwrap_or_else(|| "the engine stopped".into());
                        return Err(AcquireError::Failed(reason));
                    }
                    if let Err(reason) = self.shared.start(&mut inner) {
                        return Err(AcquireError::Failed(reason));
                    }
                    started = Some(inner.start_id);
                }
            }
        }
    }

    /// Changes 自動解放までの時間; `None` never releases. Takes effect on the running engine too.
    pub fn set_idle_release(&self, after: Option<Duration>) {
        let mut inner = self.shared.lock();
        inner.idle_release = after;
        self.shared.changed.notify_all();
    }

    /// The model of the engine that is running or being loaded; `None` when it is 停止中.
    pub fn model(&self) -> Option<String> {
        let inner = self.shared.lock();
        inner.process.as_ref().map(|running| running.model.clone())
    }

    /// Starts the engine again so that it loads the model [`Spawn`] chooses now, after the settings
    /// screen changed it (2026-11-09 owner decision: at once, not at the next translation). An
    /// engine that is translating is restarted when the translation ends; a 停止中 one is left
    /// stopped, since it was released to give its memory back.
    pub fn reload(&self) {
        let mut inner = self.shared.lock();
        if inner.shutting_down {
            return;
        }
        match inner.state {
            EngineState::Stopped => {}
            EngineState::Ready if inner.leases > 0 => inner.reload_pending = true,
            EngineState::Ready | EngineState::Loading => self.shared.restart(&mut inner),
        }
    }

    /// Ends the engine now to give its memory back, as 自動解放 does, when the window is closed
    /// and the app stays in the background (doc-1 §5). An engine that is translating stops when the
    /// translation ends; [`Engine::start`] before then keeps it up.
    pub fn release(&self) {
        let mut inner = self.shared.lock();
        if inner.shutting_down {
            return;
        }
        inner.release_id += 1;
        match inner.state {
            EngineState::Stopped => {}
            EngineState::Ready if inner.leases > 0 => inner.release_pending = true,
            EngineState::Ready | EngineState::Loading => self.shared.stop(&mut inner, None),
        }
    }

    /// The engine process's memory use in bytes while it runs (doc-1 §4.5's メモリ使用量の目安):
    /// its resident set on macOS, its working set on Windows. Both count the mmapped GGUF, which
    /// is what the OS as a whole loses to the engine (doc-1 §4.5's measurements).
    pub fn memory(&self) -> Option<u64> {
        let pid = self.shared.lock().process.as_ref()?.child.id();
        // Asked outside the lock: on Unix it runs `ps`, which the engine need not wait for.
        process_memory(pid)
    }

    /// Ends the engine for good: on app exit.
    pub fn shutdown(&self) {
        let mut inner = self.shared.lock();
        inner.shutting_down = true;
        self.shared.stop(&mut inner, None);
        self.shared.changed.notify_all();
    }

    /// Undoes [`Engine::shutdown`] when the exit it was for did not happen: on Windows the updater
    /// shuts the engine down before it starts the installer, and the app stays when the installer
    /// cannot start (doc-1 §14.2). The engine stays 停止中 and starts on the next translation.
    pub fn resume(&self) {
        let mut inner = self.shared.lock();
        if !inner.shutting_down {
            return;
        }
        inner.shutting_down = false;
        if !inner.supervising {
            inner.supervising = true;
            let supervisor = Arc::clone(&self.shared);
            thread::spawn(move || supervise(&supervisor));
        }
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        // A panic while the lock was held leaves the fields consistent (each update is a single
        // assignment), so the engine keeps working rather than taking the app down with it.
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn wait<'a>(&self, guard: MutexGuard<'a, Inner>) -> MutexGuard<'a, Inner> {
        self.changed
            .wait(guard)
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn set_state(&self, inner: &mut Inner, state: EngineState) {
        if inner.state != state {
            inner.state = state;
            (self.notify)(&inner.status());
            self.changed.notify_all();
        }
    }

    fn start(self: &Arc<Self>, inner: &mut Inner) -> Result<(), String> {
        inner.start_id += 1;
        // Whatever start this is loads the model chosen now, which is all a pending reload asked.
        inner.reload_pending = false;
        if let Err(reason) = self.spawn_process(inner, 1) {
            inner.error = Some(reason.clone());
            (self.notify)(&inner.status());
            self.changed.notify_all();
            return Err(reason);
        }
        inner.error = None;
        inner.idle_since = None;
        self.set_state(inner, EngineState::Loading);
        Ok(())
    }

    /// Spawns attempt `attempt` of the current start and the thread that waits for it to load.
    fn spawn_process(self: &Arc<Self>, inner: &mut Inner, attempt: u32) -> Result<(), String> {
        let spawned = new_api_key().and_then(|api_key| {
            let port = free_port()?;
            let Spawned { child, model } = (self.spawn)(port, &api_key)?;
            Ok(Running {
                child,
                port,
                api_key,
                model,
            })
        });
        let running = spawned.map_err(|err| format!("could not start the engine: {err}"))?;
        if let Some(pid_file) = &self.pid_file {
            let _ = fs::write(pid_file, running.child.id().to_string());
        }
        let port = running.port;
        inner.process = Some(running);
        inner.generation += 1;

        let shared = Arc::clone(self);
        let generation = inner.generation;
        thread::spawn(move || load(&shared, generation, port, attempt));
        Ok(())
    }

    fn discard_process(&self, inner: &mut Inner) {
        if let Some(mut running) = inner.process.take() {
            // SIGKILL rather than a polite SIGTERM: the engine holds nothing that needs flushing,
            // and its memory goes back to the OS either way (TASK-1 AC#3).
            let _ = running.child.kill();
            let _ = running.child.wait();
            if let Some(pid_file) = &self.pid_file {
                let _ = fs::remove_file(pid_file);
            }
        }
    }

    /// Stops the engine and starts it at once, for [`Engine::reload`].
    fn restart(self: &Arc<Self>, inner: &mut Inner) {
        self.stop(inner, None);
        // A failed start is reported through the status, as at launch.
        let _ = self.start(inner);
    }

    fn stop(&self, inner: &mut Inner, error: Option<String>) {
        self.discard_process(inner);
        inner.idle_since = None;
        inner.release_pending = false;
        if error.is_some() {
            inner.error = error;
        }
        if inner.state == EngineState::Stopped {
            (self.notify)(&inner.status());
            self.changed.notify_all();
        } else {
            self.set_state(inner, EngineState::Stopped);
        }
    }
}

impl Inner {
    fn status(&self) -> Status {
        Status {
            state: self.state,
            error: self.error.clone(),
        }
    }

    fn loading(&self, generation: u64) -> bool {
        self.generation == generation && self.state == EngineState::Loading
    }

    /// Whether the process exited on its own; reaps it if so.
    fn exited(&mut self) -> Option<String> {
        let running = self.process.as_mut()?;
        match running.child.try_wait() {
            Ok(Some(status)) => Some(format!("the engine exited ({status})")),
            Ok(None) => None,
            Err(err) => Some(format!("could not check the engine: {err}")),
        }
    }
}

/// Waits for `/health` to answer 200, which llama-server does only once the model is loaded.
fn load(shared: &Arc<Shared>, generation: u64, port: u16, attempt: u32) {
    let deadline = Instant::now() + LOAD_TIMEOUT;
    loop {
        {
            let mut inner = shared.lock();
            if !inner.loading(generation) {
                return;
            }
            if let Some(reason) = inner.exited() {
                let reason = format!("{reason} while loading");
                if attempt < START_ATTEMPTS {
                    shared.discard_process(&mut inner);
                    if let Err(spawn_error) = shared.spawn_process(&mut inner, attempt + 1) {
                        shared.stop(&mut inner, Some(spawn_error));
                    }
                } else {
                    shared.stop(&mut inner, Some(reason));
                }
                return;
            }
        }
        let healthy = health(port);
        let mut inner = shared.lock();
        if !inner.loading(generation) {
            return;
        }
        if healthy {
            if inner.leases == 0 {
                // A start nobody is waiting on (the one at app launch) is released like any other.
                inner.idle_since = Some(Instant::now());
            }
            shared.set_state(&mut inner, EngineState::Ready);
            return;
        }
        if Instant::now() >= deadline {
            let reason = format!(
                "the engine did not finish loading in {} s",
                LOAD_TIMEOUT.as_secs()
            );
            shared.stop(&mut inner, Some(reason));
            return;
        }
        drop(inner);
        thread::sleep(HEALTH_POLL);
    }
}

/// Records that a 待機中 engine exited on its own. One that exits while loading is left to its
/// loader, which may start it again ([`START_ATTEMPTS`]); stopping it here would end the start
/// with the retries unused.
fn stop_if_exited(shared: &Shared, inner: &mut Inner) -> bool {
    if inner.state != EngineState::Ready {
        return false;
    }
    let Some(reason) = inner.exited() else {
        return false;
    };
    shared.stop(inner, Some(reason));
    true
}

/// Ends the engine once 自動解放までの時間 has passed with no lease, and notices one that exited.
fn supervise(shared: &Shared) {
    let mut inner = shared.lock();
    loop {
        if inner.shutting_down {
            inner.supervising = false;
            return;
        }
        if stop_if_exited(shared, &mut inner) {
            continue;
        }
        let now = Instant::now();
        let release_at = match (
            inner.state,
            inner.leases,
            inner.idle_release,
            inner.idle_since,
        ) {
            (EngineState::Ready, 0, Some(after), Some(since)) => Some(since + after),
            _ => None,
        };
        if release_at.is_some_and(|at| now >= at) {
            shared.stop(&mut inner, None);
            continue;
        }
        let poll = inner.process.is_some().then_some(EXIT_POLL);
        let timeout = match (release_at.map(|at| at - now), poll) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        inner = match timeout {
            Some(timeout) => {
                shared
                    .changed
                    .wait_timeout(inner, timeout)
                    .unwrap_or_else(|p| p.into_inner())
                    .0
            }
            None => shared.wait(inner),
        };
    }
}

/// A free port on 127.0.0.1, chosen by the OS. It is not held until the engine binds it, so the
/// engine can find it taken and exit at once; [`START_ATTEMPTS`] covers that.
fn free_port() -> io::Result<u16> {
    Ok(TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?
        .local_addr()?
        .port())
}

/// 32 bytes from the OS's random source, as hex: a key made per start is never stored anywhere, so
/// nothing outside the app can learn it except by reading the process's environment.
fn new_api_key() -> io::Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|err| io::Error::other(err.to_string()))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// The environment variable llama-server reads `--api-key` from. Given through the environment
/// rather than the arguments, because any user on the machine can list a process's arguments
/// (`ps`), while its environment is readable only by the same user.
pub const API_KEY_ENV: &str = "LLAMA_API_KEY";

fn health(port: u16) -> bool {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let Ok(mut stream) = TcpStream::connect_timeout(&address, HEALTH_TIMEOUT) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(HEALTH_TIMEOUT));
    let _ = stream.set_write_timeout(Some(HEALTH_TIMEOUT));
    let request =
        format!("GET /health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }
    let mut head = [0u8; 12];
    stream.read_exact(&mut head).is_ok() && is_ok_status(&head)
}

/// Whether an HTTP response starts with a 200 status line (`HTTP/1.1 200`).
fn is_ok_status(head: &[u8]) -> bool {
    head.starts_with(b"HTTP/1.") && head.get(8..12) == Some(b" 200")
}

/// A GGUF in the models directory (doc-1 §10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFile {
    pub name: String,
    /// The file's size, which the settings screen gives as what the model will take in memory:
    /// doc-1 §4.5 measured the engine's resident set at the GGUF's size plus about 0.2 GB.
    pub bytes: u64,
}

/// The GGUFs in `dir`, by name. A symbolic link counts as the file it points to.
pub fn list_models(dir: &Path) -> io::Result<Vec<ModelFile>> {
    let mut models: Vec<ModelFile> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
        })
        .filter_map(|path| {
            let bytes = fs::metadata(&path).ok()?.len();
            let name = path.file_name()?.to_string_lossy().into_owned();
            Some(ModelFile { name, bytes })
        })
        .collect();
    models.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(models)
}

/// The GGUF the engine loads (doc-1 §10): `preferred` (the settings screen's choice) when it is in
/// `dir`, otherwise the default model if it is there, otherwise the first GGUF by name. A preferred
/// model that has gone falls back rather than leaving the app unable to translate; the settings
/// screen says it is missing.
pub fn choose_model(dir: &Path, preferred: Option<&str>) -> io::Result<PathBuf> {
    let models = list_models(dir)?;
    let named = |name: &str| models.iter().find(|model| model.name == name);
    preferred
        .and_then(named)
        .or_else(|| named(DEFAULT_MODEL))
        .or(models.first())
        .map(|model| dir.join(&model.name))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("no GGUF in {}", dir.display()),
            )
        })
}

/// 既定のモデル (doc-1 §4.4): 2B Q4_K_M, under the name Hugging Face publishes it as.
pub const DEFAULT_MODEL: &str = "plamo-3-translate-2b-Q4_K_M.gguf";

/// The engine's context length in tokens (doc-1 §4.5): prompt and translation together.
pub const CONTEXT_TOKENS: usize = 8192;

/// llama-server's arguments (doc-1 §4.5).
pub fn server_args(model: &Path, port: u16) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> = vec!["-m".into(), model.into()];
    let port = port.to_string();
    let context = CONTEXT_TOKENS.to_string();
    for arg in [
        "-c",
        &context,
        "--parallel",
        "1",
        "--host",
        "127.0.0.1",
        "--port",
        &port,
        // The prompt cache keeps up to 8 GiB of earlier prompts in RAM by default (R6), and
        // translations rarely share a prefix long enough to gain from it.
        "--cache-ram",
        "0",
        // Only the app talks to the engine, so the browser UI llama-server serves stays off.
        "--no-webui",
    ] {
        args.push(arg.into());
    }
    args
}

/// Ends a llama-server that an abnormal exit of the previous launch left running (doc-1 §5). The
/// PID is ended only if it still belongs to `program`, so a PID the OS has since given to another
/// process — LM Studio's own llama-server included — is left alone.
pub fn kill_leftover(pid_file: &Path, program: &Path) {
    let Ok(text) = fs::read_to_string(pid_file) else {
        return;
    };
    if let Ok(pid) = text.trim().parse::<u32>()
        && process_is(pid, program)
    {
        kill(pid);
    }
    let _ = fs::remove_file(pid_file);
}

/// Where Tauri puts the `bundle.externalBin` sidecar: next to the crate's executables, `exe` being
/// one of them, with the target triple taken off its name — in `target/<profile>/` under
/// `tauri dev` and in the bundle alike. Absolute when `exe` is, which is also what lets
/// [`kill_leftover`] recognise the process.
pub fn sidecar_beside(exe: &Path) -> PathBuf {
    exe.with_file_name(format!("llama-server{}", std::env::consts::EXE_SUFFIX))
}

const CLI_PID_PREFIX: &str = "cli-engine-";
const CLI_PID_SUFFIX: &str = ".pid";

/// The PID file of the engine that the CLI process `cli` starts. One per process, since several
/// can run at once, beside each other and the app.
pub fn cli_pid_file(data_dir: &Path, cli: u32) -> PathBuf {
    data_dir.join(format!("{CLI_PID_PREFIX}{cli}{CLI_PID_SUFFIX}"))
}

/// Ends the engines left running by CLI processes that were killed before they could end them,
/// leaving those whose CLI still runs.
pub fn kill_orphans(data_dir: &Path, program: &Path) {
    let Ok(entries) = fs::read_dir(data_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let cli = name.to_str().and_then(|name| {
            name.strip_prefix(CLI_PID_PREFIX)?
                .strip_suffix(CLI_PID_SUFFIX)?
                .parse()
                .ok()
        });
        if cli.is_some_and(|cli| !process_exists(cli)) {
            kill_leftover(&entry.path(), program);
        }
    }
}

#[cfg(unix)]
fn process_exists(pid: u32) -> bool {
    // Not `kill -0`, which also fails for another user's process. A `ps` that cannot run answers
    // nothing about the process, so it is taken to be there.
    windowless("ps")
        .args(["-p", &pid.to_string(), "-o", "pid="])
        .output()
        .map_or(true, |out| out.status.success())
}

#[cfg(windows)]
fn process_exists(pid: u32) -> bool {
    image_path(pid).is_some()
}

#[cfg(unix)]
fn process_is(pid: u32, program: &Path) -> bool {
    // `comm` is the argv[0] the process was started with, which is the absolute path the app
    // spawns the sidecar by.
    windowless("ps")
        .args(["-p", &pid.to_string(), "-o", "comm="])
        .output()
        .is_ok_and(|out| Path::new(String::from_utf8_lossy(&out.stdout).trim()) == program)
}

#[cfg(windows)]
fn process_is(pid: u32, program: &Path) -> bool {
    // The full path, not the image name tasklist reports: any other llama-server.exe has the same
    // name. Windows paths are case-insensitive, and either side may carry the `\\?\` prefix.
    // Resolved because Windows names a process by where its file really is, while `program` is the
    // path it was started by: the two differ when a junction leads to the install folder.
    let normalize = |path: &Path| {
        let resolved = path.canonicalize();
        let path = resolved.as_deref().unwrap_or(path).to_string_lossy();
        path.strip_prefix(r"\\?\").unwrap_or(&path).to_lowercase()
    };
    image_path(pid).is_some_and(|image| normalize(&image) == normalize(program))
}

#[cfg(windows)]
fn image_path(pid: u32) -> Option<PathBuf> {
    use std::ffi::{OsString, c_void};
    use std::os::windows::ffi::OsStringExt;

    // Declared by hand rather than through windows-sys: three kernel32 functions, which std
    // already links, do not justify a new dependency.
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit_handle: i32, pid: u32) -> *mut c_void;
        fn QueryFullProcessImageNameW(
            process: *mut c_void,
            flags: u32,
            name: *mut u16,
            size: *mut u32,
        ) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

    let mut name = vec![0u16; 32_768];
    let mut size = name.len() as u32;
    // SAFETY: the handle is checked for null and closed before leaving the block; `name` holds
    // `size` u16s, and the call writes at most that many and stores the length it wrote in `size`.
    let found = unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let found = QueryFullProcessImageNameW(process, 0, name.as_mut_ptr(), &mut size) != 0;
        CloseHandle(process);
        found
    };
    found.then(|| PathBuf::from(OsString::from_wide(&name[..size as usize])))
}

#[cfg(unix)]
fn kill(pid: u32) {
    let _ = windowless("kill")
        .args(["-KILL", &pid.to_string()])
        .status();
}

#[cfg(windows)]
fn kill(pid: u32) {
    let _ = windowless("taskkill")
        .args(["/PID", &pid.to_string(), "/F"])
        .status();
}

/// A process's resident set in bytes, from `ps` (in KiB on both macOS and Linux).
#[cfg(unix)]
fn process_memory(pid: u32) -> Option<u64> {
    let out = windowless("ps")
        .args(["-p", &pid.to_string(), "-o", "rss="])
        .output()
        .ok()?;
    let kib: u64 = String::from_utf8_lossy(&out.stdout).trim().parse().ok()?;
    Some(kib * 1024)
}

/// A process's working set in bytes.
#[cfg(windows)]
fn process_memory(pid: u32) -> Option<u64> {
    use std::ffi::c_void;

    // PROCESS_MEMORY_COUNTERS from psapi.h.
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    // kernel32 exports GetProcessMemoryInfo as K32GetProcessMemoryInfo, so psapi need not be
    // linked; declared by hand for the reason `image_path` gives.
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit_handle: i32, pid: u32) -> *mut c_void;
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut Counters, cb: u32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const PROCESS_VM_READ: u32 = 0x0010;

    let size = std::mem::size_of::<Counters>() as u32;
    let mut counters = Counters {
        cb: size,
        ..Counters::default()
    };
    // SAFETY: the handle is checked for null and closed before leaving the block; `counters` is a
    // PROCESS_MEMORY_COUNTERS whose `cb` and the size passed both state its size.
    let read = unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid);
        if process.is_null() {
            return None;
        }
        let read = K32GetProcessMemoryInfo(process, &mut counters, size) != 0;
        CloseHandle(process);
        read
    };
    read.then_some(counters.working_set_size as u64)
}

/// A `Command` that opens no console window on Windows, where a GUI app's child would otherwise get
/// one.
pub fn windowless(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    const MODEL: &str = "stand-in.gguf";

    fn spawned(child: io::Result<Child>) -> io::Result<Spawned> {
        child.map(|child| Spawned {
            child,
            model: MODEL.into(),
        })
    }

    /// A stand-in engine: a `sleep` process for the process side, and a thread that answers
    /// `/health` on the chosen port once `ready` is set — or never, while it is clear. `spawns`
    /// counts the ones that came up, not the attempts [`START_ATTEMPTS`] allows.
    struct Fake {
        ready: Arc<AtomicBool>,
        spawns: Arc<AtomicUsize>,
        states: Arc<Mutex<Vec<EngineState>>>,
    }

    impl Fake {
        fn new() -> Fake {
            Fake {
                ready: Arc::new(AtomicBool::new(true)),
                spawns: Arc::new(AtomicUsize::new(0)),
                states: Arc::new(Mutex::new(Vec::new())),
            }
        }

        fn engine(&self, pid_file: Option<PathBuf>) -> Engine {
            let ready = Arc::clone(&self.ready);
            let spawns = Arc::clone(&self.spawns);
            let states = Arc::clone(&self.states);
            Engine::new(
                Box::new(move |port, _| {
                    if !serve_health(port, Arc::clone(&ready)) {
                        return spawned(Command::new("false").spawn());
                    }
                    spawns.fetch_add(1, Ordering::SeqCst);
                    spawned(Command::new("sleep").arg("60").spawn())
                }),
                Box::new(move |status| states.lock().unwrap().push(status.state)),
                pid_file,
            )
        }

        fn states(&self) -> Vec<EngineState> {
            self.states.lock().unwrap().clone()
        }
    }

    /// How long the fake waits for its port. A child that another test spawns while [`free_port`]
    /// holds the port inherits the socket and keeps the port taken until it execs, which took up
    /// to about 20 ms when measured.
    const PORT_WAIT: Duration = Duration::from_secs(1);

    /// Whether the fake could take the port. Unlike llama-server it waits for a taken one: a start
    /// that a test releases at once would otherwise end before its retry, and `Fake::spawns` would
    /// miss it.
    fn serve_health(port: u16, ready: Arc<AtomicBool>) -> bool {
        let deadline = Instant::now() + PORT_WAIT;
        let listener = loop {
            match TcpListener::bind((Ipv4Addr::LOCALHOST, port)) {
                Ok(listener) => break listener,
                Err(_) if Instant::now() < deadline => thread::sleep(Duration::from_millis(1)),
                Err(_) => return false,
            }
        };
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut buf = [0u8; 512];
                let _ = stream.read(&mut buf);
                let line: &[u8] = if ready.load(Ordering::SeqCst) {
                    b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n"
                } else {
                    b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n"
                };
                let _ = stream.write_all(line);
            }
        });
        true
    }

    fn wait_for(engine: &Engine, state: EngineState) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while engine.status().state != state {
            assert!(Instant::now() < deadline, "engine never reached {state:?}");
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("tiny-translator-{}-{name}", std::process::id()))
    }

    #[test]
    fn start_reports_loading_then_ready() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.start();
        wait_for(&engine, EngineState::Ready);
        assert_eq!(fake.states(), [EngineState::Loading, EngineState::Ready]);
        engine.shutdown();
    }

    #[test]
    fn each_start_hands_a_new_key_to_the_process_and_the_lease() {
        let keys = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&keys);
        let engine = Engine::new(
            Box::new(move |port, key: &str| {
                seen.lock().unwrap().push(key.to_owned());
                if !serve_health(port, Arc::new(AtomicBool::new(true))) {
                    return spawned(Command::new("false").spawn());
                }
                spawned(Command::new("sleep").arg("60").spawn())
            }),
            Box::new(|_| {}),
            None,
        );
        engine.set_idle_release(Some(Duration::from_millis(100)));
        let last_key = || keys.lock().unwrap().last().cloned().unwrap();
        // Compared with the last key handed out, since a port lost to the race START_ATTEMPTS
        // covers adds an attempt of its own.
        let first = engine.acquire().unwrap().api_key().to_owned();
        assert_eq!(first, last_key());
        wait_for(&engine, EngineState::Stopped);
        let second = engine.acquire().unwrap().api_key().to_owned();
        assert_eq!(second, last_key());
        assert_ne!(first, second);
        assert_eq!(first.len(), 64);
        assert!(first.bytes().all(|b| b.is_ascii_hexdigit()));
        engine.shutdown();
    }

    #[test]
    fn a_lease_names_the_model_its_process_loaded() {
        let engine = Fake::new().engine(None);
        assert_eq!(engine.model(), None);
        assert_eq!(engine.acquire().unwrap().model(), MODEL);
        assert_eq!(engine.model().as_deref(), Some(MODEL));
        engine.shutdown();
    }

    #[test]
    fn acquire_waits_for_loading_to_finish() {
        let fake = Fake::new();
        fake.ready.store(false, Ordering::SeqCst);
        let engine = fake.engine(None);
        engine.start();
        let ready = Arc::clone(&fake.ready);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(300));
            ready.store(true, Ordering::SeqCst);
        });
        let started = Instant::now();
        let lease = engine.acquire().unwrap();
        assert!(started.elapsed() >= Duration::from_millis(250));
        assert_eq!(engine.status().state, EngineState::Ready);
        assert!(lease.port() > 0);
        assert_eq!(fake.spawns.load(Ordering::SeqCst), 1);
        drop(lease);
        engine.shutdown();
    }

    #[test]
    fn idle_release_stops_the_engine_and_acquire_starts_it_again() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.set_idle_release(Some(Duration::from_millis(200)));
        drop(engine.acquire().unwrap());
        wait_for(&engine, EngineState::Stopped);

        let lease = engine.acquire().unwrap();
        assert_eq!(fake.spawns.load(Ordering::SeqCst), 2);
        drop(lease);
        assert_eq!(
            fake.states(),
            [
                EngineState::Loading,
                EngineState::Ready,
                EngineState::Stopped,
                EngineState::Loading,
                EngineState::Ready,
            ]
        );
        engine.shutdown();
    }

    #[test]
    fn a_held_lease_keeps_the_engine_up() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.set_idle_release(Some(Duration::from_millis(100)));
        let lease = engine.acquire().unwrap();
        thread::sleep(Duration::from_millis(400));
        assert_eq!(engine.status().state, EngineState::Ready);
        drop(lease);
        wait_for(&engine, EngineState::Stopped);
        engine.shutdown();
    }

    #[test]
    fn no_idle_release_keeps_the_engine_up() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.set_idle_release(Some(Duration::from_millis(100)));
        engine.set_idle_release(None);
        drop(engine.acquire().unwrap());
        thread::sleep(Duration::from_millis(400));
        assert_eq!(engine.status().state, EngineState::Ready);
        engine.shutdown();
    }

    #[test]
    fn an_early_exit_while_loading_is_retried() {
        let ports = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&ports);
        let states = Arc::new(Mutex::new(Vec::new()));
        let heard = Arc::clone(&states);
        let ready = Arc::new(AtomicBool::new(true));
        let engine = Engine::new(
            Box::new(move |port, _| {
                let mut seen = seen.lock().unwrap();
                seen.push(port);
                if seen.len() == 1 || !serve_health(port, Arc::clone(&ready)) {
                    return spawned(Command::new("false").spawn());
                }
                spawned(Command::new("sleep").arg("60").spawn())
            }),
            Box::new(move |status: &Status| heard.lock().unwrap().push(status.state)),
            None,
        );
        let lease = engine.acquire().unwrap();
        let ports = ports.lock().unwrap().clone();
        assert!(ports.len() >= 2, "{ports:?}");
        assert_eq!(lease.port(), *ports.last().unwrap());
        // The retries stay inside 読み込み中: the screen never sees the engine stop in between.
        assert_eq!(
            *states.lock().unwrap(),
            [EngineState::Loading, EngineState::Ready]
        );
        drop(lease);
        engine.shutdown();
    }

    #[test]
    fn the_supervisor_leaves_an_exit_while_loading_to_the_loader() {
        let ready = Arc::new(AtomicBool::new(false));
        let engine = Engine::new(
            Box::new(move |port, _| {
                serve_health(port, Arc::clone(&ready));
                spawned(Command::new("false").spawn())
            }),
            Box::new(|_| {}),
            None,
        );
        engine.start();
        // Holding the lock keeps the loader from seeing the exit first, which is the order that
        // used to end the start without its retries.
        let mut inner = engine.shared.lock();
        assert_eq!(inner.state, EngineState::Loading);
        thread::sleep(Duration::from_millis(200));
        assert!(!stop_if_exited(&engine.shared, &mut inner));
        assert_eq!(inner.state, EngineState::Loading);
        assert!(inner.process.is_some());
        drop(inner);
        engine.shutdown();
    }

    #[test]
    fn a_ready_engine_that_exits_is_reported_as_stopped() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.start();
        wait_for(&engine, EngineState::Ready);
        let pid = engine.shared.lock().process.as_ref().unwrap().child.id();
        Command::new("kill")
            .args(["-KILL", &pid.to_string()])
            .status()
            .unwrap();
        wait_for(&engine, EngineState::Stopped);
        let error = engine.status().error.unwrap();
        assert!(error.contains("exited"), "{error}");
        engine.shutdown();
    }

    #[test]
    fn a_failed_spawn_is_reported() {
        let engine = Engine::new(
            Box::new(|_, _| {
                Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "no GGUF in /models",
                ))
            }),
            Box::new(|_| {}),
            None,
        );
        let err = engine.acquire().err().unwrap();
        assert_eq!(
            err,
            AcquireError::Failed("could not start the engine: no GGUF in /models".into())
        );
        assert_eq!(engine.status().state, EngineState::Stopped);
        assert_eq!(
            engine.status().error.as_deref(),
            Some("could not start the engine: no GGUF in /models")
        );
    }

    #[test]
    fn an_engine_that_exits_while_loading_is_reported() {
        let engine = Engine::new(
            Box::new(|_, _| spawned(Command::new("false").spawn())),
            Box::new(|_| {}),
            None,
        );
        let err = engine.acquire().err().unwrap();
        let AcquireError::Failed(reason) = err else {
            panic!("{err:?}")
        };
        assert!(reason.contains("exited"), "{reason}");
        assert!(reason.contains("while loading"), "{reason}");
    }

    #[test]
    fn shutdown_ends_the_process_and_removes_the_pid_file() {
        let pid_file = temp_path("shutdown.pid");
        let fake = Fake::new();
        let engine = fake.engine(Some(pid_file.clone()));
        engine.start();
        wait_for(&engine, EngineState::Ready);
        let pid: u32 = fs::read_to_string(&pid_file).unwrap().parse().unwrap();
        assert!(alive(pid));
        engine.shutdown();
        assert!(!alive(pid));
        assert!(!pid_file.exists());
        assert_eq!(engine.acquire().err(), Some(AcquireError::ShuttingDown));
    }

    #[test]
    fn a_resumed_engine_translates_and_releases_again() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.start();
        wait_for(&engine, EngineState::Ready);
        engine.shutdown();
        assert_eq!(engine.acquire().err(), Some(AcquireError::ShuttingDown));
        let ended = Instant::now() + Duration::from_secs(5);
        while engine.shared.lock().supervising {
            assert!(Instant::now() < ended, "the supervisor did not end");
            thread::sleep(Duration::from_millis(10));
        }

        engine.resume();
        engine.set_idle_release(Some(Duration::from_millis(100)));
        drop(engine.acquire().unwrap());
        assert_eq!(fake.spawns.load(Ordering::SeqCst), 2);
        // Only a running supervisor releases the engine.
        wait_for(&engine, EngineState::Stopped);
        engine.shutdown();
    }

    #[test]
    fn kill_leftover_ends_only_the_named_program() {
        let sleep = Path::new("/bin/sleep");
        let pid_file = temp_path("leftover.pid");

        let mut other = Command::new(sleep).arg("60").spawn().unwrap();
        fs::write(&pid_file, other.id().to_string()).unwrap();
        kill_leftover(&pid_file, Path::new("/opt/elsewhere/llama-server"));
        assert!(
            other.try_wait().unwrap().is_none(),
            "a process of another program was ended"
        );
        assert!(!pid_file.exists());
        other.kill().unwrap();
        other.wait().unwrap();

        let mut leftover = Command::new(sleep).arg("60").spawn().unwrap();
        fs::write(&pid_file, leftover.id().to_string()).unwrap();
        kill_leftover(&pid_file, sleep);
        assert!(
            leftover.wait().unwrap().code().is_none(),
            "the leftover was not killed"
        );
        assert!(!pid_file.exists());
    }

    fn alive(pid: u32) -> bool {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success()
    }

    #[test]
    fn status_line_must_be_200() {
        assert!(is_ok_status(b"HTTP/1.1 200 OK"));
        assert!(!is_ok_status(b"HTTP/1.1 503 Service"));
        assert!(!is_ok_status(b"garbage"));
    }

    #[test]
    fn choose_model_prefers_the_choice_then_the_default_then_name_order() {
        let dir = temp_path("models");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert!(choose_model(&dir, None).is_err());
        for name in [
            "notes.txt",
            "plamo-3-translate-8b-Q4_K_M.gguf",
            "plamo-3-translate-0.8b-Q4_K_M.GGUF",
        ] {
            fs::write(dir.join(name), "").unwrap();
        }
        assert_eq!(
            choose_model(&dir, None).unwrap(),
            dir.join("plamo-3-translate-0.8b-Q4_K_M.GGUF")
        );
        fs::write(dir.join(DEFAULT_MODEL), "").unwrap();
        assert_eq!(choose_model(&dir, None).unwrap(), dir.join(DEFAULT_MODEL));
        assert_eq!(
            choose_model(&dir, Some("plamo-3-translate-8b-Q4_K_M.gguf")).unwrap(),
            dir.join("plamo-3-translate-8b-Q4_K_M.gguf")
        );
        // A choice that has gone falls back as if none were made; so does a file that is no GGUF.
        for gone in ["plamo-3-translate-31b.gguf", "notes.txt"] {
            assert_eq!(
                choose_model(&dir, Some(gone)).unwrap(),
                dir.join(DEFAULT_MODEL)
            );
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn list_models_gives_each_gguf_with_its_size_by_name() {
        let dir = temp_path("model-list");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("b.gguf"), "12345").unwrap();
        fs::write(dir.join("a.GGUF"), "1").unwrap();
        fs::write(dir.join("c.txt"), "").unwrap();
        std::os::unix::fs::symlink(dir.join("b.gguf"), dir.join("link.gguf")).unwrap();
        std::os::unix::fs::symlink(dir.join("gone"), dir.join("dangling.gguf")).unwrap();
        let file = |name: &str, bytes| ModelFile {
            name: name.into(),
            bytes,
        };
        assert_eq!(
            list_models(&dir).unwrap(),
            [file("a.GGUF", 1), file("b.gguf", 5), file("link.gguf", 5)]
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn reload_restarts_an_idle_engine_at_once() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.start();
        wait_for(&engine, EngineState::Ready);
        engine.reload();
        wait_for(&engine, EngineState::Ready);
        assert_eq!(fake.spawns.load(Ordering::SeqCst), 2);
        assert_eq!(
            fake.states(),
            [
                EngineState::Loading,
                EngineState::Ready,
                EngineState::Stopped,
                EngineState::Loading,
                EngineState::Ready,
            ]
        );
        engine.shutdown();
    }

    #[test]
    fn reload_waits_for_the_translation_that_holds_the_engine() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        let lease = engine.acquire().unwrap();
        engine.reload();
        thread::sleep(Duration::from_millis(200));
        assert_eq!(engine.status().state, EngineState::Ready);
        assert_eq!(fake.spawns.load(Ordering::SeqCst), 1);
        drop(lease);
        wait_for(&engine, EngineState::Ready);
        let deadline = Instant::now() + Duration::from_secs(5);
        while fake.spawns.load(Ordering::SeqCst) < 2 {
            assert!(Instant::now() < deadline, "never reloaded");
            thread::sleep(Duration::from_millis(10));
        }
        wait_for(&engine, EngineState::Ready);
        engine.shutdown();
    }

    #[test]
    fn reload_leaves_a_released_engine_stopped() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.reload();
        thread::sleep(Duration::from_millis(200));
        assert_eq!(engine.status().state, EngineState::Stopped);
        assert_eq!(fake.spawns.load(Ordering::SeqCst), 0);
        engine.shutdown();
    }

    #[test]
    fn release_stops_an_idle_engine_at_once() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.set_idle_release(None);
        engine.start();
        wait_for(&engine, EngineState::Ready);
        engine.release();
        assert_eq!(engine.status().state, EngineState::Stopped);
        assert_eq!(engine.memory(), None);
        engine.shutdown();
    }

    #[test]
    fn release_stops_a_loading_engine() {
        let fake = Fake::new();
        fake.ready.store(false, Ordering::SeqCst);
        let engine = fake.engine(None);
        engine.start();
        engine.release();
        assert_eq!(engine.status().state, EngineState::Stopped);
        fake.ready.store(true, Ordering::SeqCst);
        thread::sleep(Duration::from_millis(300));
        assert_eq!(engine.status().state, EngineState::Stopped);
        engine.shutdown();
    }

    #[test]
    fn release_waits_for_the_translation_that_holds_the_engine() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.set_idle_release(None);
        let lease = engine.acquire().unwrap();
        engine.release();
        assert_eq!(engine.status().state, EngineState::Ready);
        drop(lease);
        assert_eq!(engine.status().state, EngineState::Stopped);
        engine.shutdown();
    }

    #[test]
    fn release_ends_an_acquire_waiting_on_the_load_without_starting_again() {
        let fake = Fake::new();
        fake.ready.store(false, Ordering::SeqCst);
        let engine = Arc::new(fake.engine(None));
        engine.start();
        let waiting = {
            let engine = Arc::clone(&engine);
            thread::spawn(move || engine.acquire().err())
        };
        thread::sleep(Duration::from_millis(100));
        engine.release();
        assert_eq!(waiting.join().unwrap(), Some(AcquireError::Released));
        thread::sleep(Duration::from_millis(200));
        assert_eq!(engine.status().state, EngineState::Stopped);
        assert_eq!(fake.spawns.load(Ordering::SeqCst), 1);
        engine.shutdown();
    }

    #[test]
    fn an_acquire_after_a_release_starts_the_engine() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.start();
        engine.release();
        drop(engine.acquire().unwrap());
        assert_eq!(fake.spawns.load(Ordering::SeqCst), 2);
        engine.shutdown();
    }

    #[test]
    fn start_keeps_up_an_engine_whose_release_was_waiting() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        engine.set_idle_release(None);
        let lease = engine.acquire().unwrap();
        engine.release();
        engine.start();
        drop(lease);
        thread::sleep(Duration::from_millis(200));
        assert_eq!(engine.status().state, EngineState::Ready);
        assert_eq!(fake.spawns.load(Ordering::SeqCst), 1);
        engine.shutdown();
    }

    #[test]
    fn memory_is_known_only_while_the_process_runs() {
        let fake = Fake::new();
        let engine = fake.engine(None);
        assert_eq!(engine.memory(), None);
        engine.start();
        wait_for(&engine, EngineState::Ready);
        assert!(engine.memory().is_some_and(|bytes| bytes > 0));
        engine.shutdown();
        assert_eq!(engine.memory(), None);
    }

    #[test]
    fn server_args_bind_localhost_with_one_slot() {
        let args = server_args(Path::new("/m/model.gguf"), 4321);
        let args: Vec<_> = args.iter().map(|a| a.to_str().unwrap()).collect();
        assert_eq!(
            args,
            [
                "-m",
                "/m/model.gguf",
                "-c",
                "8192",
                "--parallel",
                "1",
                "--host",
                "127.0.0.1",
                "--port",
                "4321",
                "--cache-ram",
                "0",
                "--no-webui",
            ]
        );
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;

    #[test]
    fn kill_leftover_ends_only_the_program_at_the_same_path() {
        let system32 = Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32");
        let ping = system32.join("PING.EXE");
        let pid_file = std::env::temp_dir().join(format!(
            "tiny-translator-leftover-{}.pid",
            std::process::id()
        ));
        let spawn = || {
            Command::new(&ping)
                .args(["-n", "60", "127.0.0.1"])
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };

        // Same file name, another directory: what an unrelated llama-server.exe looks like.
        let mut other = spawn();
        fs::write(&pid_file, other.id().to_string()).unwrap();
        kill_leftover(&pid_file, Path::new(r"C:\elsewhere\PING.EXE"));
        assert!(
            other.try_wait().unwrap().is_none(),
            "a process of another program was ended"
        );
        assert!(!pid_file.exists());
        other.kill().unwrap();
        other.wait().unwrap();

        let mut leftover = spawn();
        fs::write(&pid_file, leftover.id().to_string()).unwrap();
        let differently_cased = system32.join("ping.exe").to_string_lossy().to_uppercase();
        kill_leftover(&pid_file, Path::new(&differently_cased));
        assert_eq!(
            leftover.wait().unwrap().code(),
            Some(1),
            "the leftover was not killed"
        );
        assert!(!pid_file.exists());
    }

    #[test]
    fn a_leftover_started_through_a_junction_is_ended() {
        let dir =
            std::env::temp_dir().join(format!("tiny-translator-junction-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let (real, link) = (dir.join("real"), dir.join("link"));
        fs::create_dir_all(&real).unwrap();
        let system32 = Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32");
        fs::copy(system32.join("PING.EXE"), real.join("PING.EXE")).unwrap();
        // A junction rather than a symbolic link, which needs a privilege to make.
        let made = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([&link, &real])
            .stdout(std::process::Stdio::null())
            .status()
            .unwrap();
        assert!(made.success());

        let program = link.join("PING.EXE");
        let mut leftover = Command::new(&program)
            .args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let pid_file = dir.join("engine.pid");
        fs::write(&pid_file, leftover.id().to_string()).unwrap();
        kill_leftover(&pid_file, &program);
        // Windows may still be ending the process when taskkill returns.
        let deadline = Instant::now() + Duration::from_secs(5);
        let ended = loop {
            let exited = leftover.try_wait().unwrap().is_some();
            if exited || Instant::now() >= deadline {
                break exited;
            }
            thread::sleep(Duration::from_millis(10));
        };
        let _ = leftover.kill();
        leftover.wait().unwrap();
        fs::remove_dir(&link).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert!(ended, "the leftover was not killed");
    }
}

/// Apart from the two modules above, so that the test runs on both.
#[cfg(test)]
mod orphan_tests {
    use super::*;

    #[cfg(unix)]
    fn long_running() -> (PathBuf, Vec<&'static str>) {
        ("/bin/sleep".into(), vec!["60"])
    }

    #[cfg(windows)]
    fn long_running() -> (PathBuf, Vec<&'static str>) {
        let root = std::env::var_os("SystemRoot").unwrap();
        (
            Path::new(&root).join("System32").join("PING.EXE"),
            vec!["-n", "60", "127.0.0.1"],
        )
    }

    #[test]
    fn only_the_engines_of_cli_processes_that_are_gone_are_ended() {
        let dir =
            std::env::temp_dir().join(format!("tiny-translator-orphans-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let (program, args) = long_running();
        let engine = || {
            Command::new(&program)
                .args(&args)
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let mut gone = engine();
        gone.kill().unwrap();
        gone.wait().unwrap();

        let (mut orphan, mut in_use, mut of_app) = (engine(), engine(), engine());
        let orphan_file = cli_pid_file(&dir, gone.id());
        let in_use_file = cli_pid_file(&dir, std::process::id());
        let app_file = dir.join("engine.pid");
        for (file, engine) in [
            (&orphan_file, &orphan),
            (&in_use_file, &in_use),
            (&app_file, &of_app),
        ] {
            fs::write(file, engine.id().to_string()).unwrap();
        }
        kill_orphans(&dir, &program);

        assert!(!orphan.wait().unwrap().success());
        assert!(!orphan_file.exists());
        for (file, engine) in [(&in_use_file, &mut in_use), (&app_file, &mut of_app)] {
            assert!(engine.try_wait().unwrap().is_none());
            assert!(file.exists());
            engine.kill().unwrap();
            engine.wait().unwrap();
        }
        fs::remove_dir_all(&dir).unwrap();
    }
}
