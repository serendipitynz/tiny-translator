//! The CLI (doc-1 §15): translating a file or the standard input without the app's window.
//!
//! It shares the app's models, engine and settings, but not its processes: it starts an engine of
//! its own and ends it before it exits, so it works whether or not the app runs. Its translations
//! are not saved to 翻訳履歴 (2026-12-24 owner decision).

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use crate::engine::{self, Engine};
use crate::settings::{self, Settings};
use crate::translate::{self, Translator};
use crate::{clipboard, document, format, language};

const NAME: &str = "tiny-translator-cli";

/// tauri.conf.json's `identifier`, which names the app's directories. The CLI has no Tauri app to
/// ask for them.
const IDENTIFIER: &str = "com.serendipitynz.tiny-translator";

const USAGE_ERROR: u8 = 2;

const BOM: char = '\u{FEFF}';

const FORMATS: [&str; 6] = ["text", "markdown", "json", "arb", "strings", "html"];

pub fn run() -> ExitCode {
    let args = match parse(std::env::args_os().skip(1)) {
        Ok(Invocation::Translate(args)) => args,
        Ok(Invocation::Help) => return print(&help()),
        Ok(Invocation::Version) => {
            return print(&format!("{NAME} {}\n", env!("CARGO_PKG_VERSION")));
        }
        Err(reason) => return usage_error(&reason),
    };
    if args.input == Input::Unnamed && io::stdin().is_terminal() {
        return usage_error("no FILE, and nothing is piped to the standard input");
    }
    match translate(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("{NAME}: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn print(text: &str) -> ExitCode {
    match io::stdout().write_all(text.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn usage_error(reason: &str) -> ExitCode {
    eprintln!("{NAME}: {reason}\nTry '{NAME} --help'.");
    ExitCode::from(USAGE_ERROR)
}

fn help() -> String {
    let mut languages = String::new();
    for row in language::CODES.chunks(15) {
        languages.push_str("\n  ");
        languages.push_str(&row.join(" "));
    }
    format!(
        "Translate a file with tiny-translator's model and engine.

Usage: {NAME} [OPTIONS] [FILE]

FILE is read as UTF-8. Without it, or when it is '-', the standard input is translated.

Options:
  -t, --to <LANG>        Target language. Default: chosen by the app's language priorities
  -f, --from <LANG>      Source language. Default: detected
      --format <FORMAT>  auto, text, markdown, json, arb, strings or html. Default: auto,
                         which goes by FILE's extension, then by the text itself
  -o, --output <FILE>    Write the translation here instead of to the standard output
  -h, --help             Print this help
  -V, --version          Print the version

The model, the language priorities and the keys left untranslated are the app's settings.

Languages:{languages}
"
    )
}

#[derive(Debug, PartialEq, Eq)]
enum Invocation {
    Translate(Args),
    Help,
    Version,
}

#[derive(Debug, PartialEq, Eq)]
enum Input {
    /// No FILE was given: the standard input, unless it is a terminal.
    Unnamed,
    Stdin,
    File(PathBuf),
}

#[derive(Debug, PartialEq, Eq)]
struct Args {
    input: Input,
    output: Option<PathBuf>,
    to: Option<&'static str>,
    from: Option<&'static str>,
    /// `None` is `auto`.
    format: Option<&'static str>,
}

/// Reads the arguments by hand: five options do not justify an argument parser crate.
fn parse(args: impl Iterator<Item = OsString>) -> Result<Invocation, String> {
    let mut parsed = Args {
        input: Input::Unnamed,
        output: None,
        to: None,
        from: None,
        format: None,
    };
    let mut args = args;
    let mut only_files = false;
    while let Some(arg) = args.next() {
        // A name that is not Unicode can only be a file: every option is ASCII.
        let text = arg.to_str().unwrap_or_default().to_owned();
        if only_files || !text.starts_with('-') || text == "-" {
            if parsed.input != Input::Unnamed {
                return Err("more than one FILE".into());
            }
            parsed.input = if text == "-" && !only_files {
                Input::Stdin
            } else {
                Input::File(arg.into())
            };
            continue;
        }
        if text == "--" {
            only_files = true;
            continue;
        }
        let (name, attached) = match text.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name, Some(OsString::from(value))),
            _ => (text.as_str(), None),
        };
        if matches!(name, "-h" | "--help" | "-V" | "--version") && attached.is_none() {
            return Ok(if matches!(name, "-h" | "--help") {
                Invocation::Help
            } else {
                Invocation::Version
            });
        }
        if !matches!(
            name,
            "-t" | "--to" | "-f" | "--from" | "--format" | "-o" | "--output"
        ) {
            return Err(format!("unknown option '{text}'"));
        }
        let value = attached
            .or_else(|| args.next())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| format!("'{name}' needs a value"))?;
        match name {
            "-o" | "--output" => parsed.output = Some(value.into()),
            "--format" => parsed.format = format_named(&value.to_string_lossy())?,
            "-t" | "--to" => parsed.to = Some(language_named(&value.to_string_lossy())?),
            _ => parsed.from = Some(language_named(&value.to_string_lossy())?),
        }
    }
    Ok(Invocation::Translate(parsed))
}

fn language_named(code: &str) -> Result<&'static str, String> {
    language::CODES
        .into_iter()
        .find(|known| known.eq_ignore_ascii_case(code))
        .ok_or_else(|| format!("unknown language '{code}'"))
}

fn format_named(name: &str) -> Result<Option<&'static str>, String> {
    if name == "auto" {
        return Ok(None);
    }
    FORMATS
        .into_iter()
        .find(|known| *known == name)
        .map(Some)
        .ok_or_else(|| format!("unknown format '{name}'"))
}

fn translate(args: &Args) -> Result<(), String> {
    if let Some(output) = &args.output {
        // Found out now rather than after the minutes a long text takes.
        let dir = output.parent().filter(|dir| !dir.as_os_str().is_empty());
        if output.is_dir() || dir.is_some_and(|dir| !dir.is_dir()) {
            return Err(format!("cannot write a file at {}", output.display()));
        }
        // Replacing the file would get past this, against what its owner asked for.
        if fs::metadata(output).is_ok_and(|file| file.permissions().readonly()) {
            return Err(format!("{} is read-only", output.display()));
        }
    }
    let source = Source::read(&args.input)?;
    let translation = if source.text.trim().is_empty() {
        source.text.clone()
    } else {
        let dirs = Dirs::of_app()?;
        let settings = read_settings(&dirs.data.join("settings.json"));
        translate_text(&source.text, args, &settings, &dirs)?
    };
    let bytes = source.dressed(translation);
    match &args.output {
        Some(path) => write_whole(path, bytes.as_bytes())
            .map_err(|err| format!("could not write {}: {err}", path.display())),
        None => {
            let mut out = io::stdout().lock();
            out.write_all(bytes.as_bytes())
                .and_then(|()| out.flush())
                .map_err(|err| format!("could not write the translation: {err}"))
        }
    }
}

/// Writes `bytes` to `path` through a temporary file beside it, so that a write cut short (a full
/// disk) leaves the file that was there as it was: `path` may be the file that was translated.
fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let existing = match fs::metadata(path) {
        Ok(existing) => Some(existing),
        Err(err) if err.kind() == io::ErrorKind::NotFound => None,
        Err(err) => return Err(err),
    };
    // A device or a pipe holds nothing to lose, and must not be replaced by a file.
    if existing
        .as_ref()
        .is_some_and(|existing| !existing.is_file())
    {
        return fs::write(path, bytes);
    }
    // Where a symbolic link leads, so that the link itself is not what gets replaced.
    let target = if existing.is_some() {
        path.canonicalize()?
    } else {
        path.to_owned()
    };
    let mut name = std::ffi::OsString::from(".");
    name.push(target.file_name().unwrap_or_default());
    name.push(format!(".{}.tmp", std::process::id()));
    let temporary = target.with_file_name(name);
    let written = fs::File::create_new(&temporary).and_then(|mut file| {
        file.write_all(bytes)?;
        if let Some(existing) = &existing {
            file.set_permissions(existing.permissions())?;
        }
        // Some file systems report a full disk only here.
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, &target)
    });
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

/// The app's settings, or the defaults when they cannot be read. The file is left as it is: moving
/// an unreadable one aside is the app's to do, which tells the user where it went.
fn read_settings(path: &Path) -> Settings {
    settings::read(path).unwrap_or_else(|reason| {
        eprintln!("{NAME}: using the default settings: {reason}");
        Settings::default()
    })
}

/// The text to translate, with what its file had around it.
#[derive(Debug, PartialEq, Eq)]
struct Source {
    /// Without a byte order mark, its lines broken by LF, as the source pane holds a text (doc-1
    /// §7.1).
    text: String,
    bom: bool,
    crlf: bool,
}

impl Source {
    fn read(input: &Input) -> Result<Source, String> {
        let mut bytes = Vec::new();
        let name = match input {
            Input::File(path) => {
                bytes = fs::read(path)
                    .map_err(|err| format!("could not read {}: {err}", path.display()))?;
                path.display().to_string()
            }
            Input::Stdin | Input::Unnamed => {
                io::stdin()
                    .lock()
                    .read_to_end(&mut bytes)
                    .map_err(|err| format!("could not read the standard input: {err}"))?;
                "the standard input".to_owned()
            }
        };
        String::from_utf8(bytes)
            .map(Source::new)
            .map_err(|_| format!("{name} is not UTF-8 text"))
    }

    fn new(text: String) -> Source {
        let (text, bom) = match text.strip_prefix(BOM) {
            Some(rest) => (rest.to_owned(), true),
            None => (text, false),
        };
        // A file that mixes line breaks has no one kind to give back, and gets LF.
        let crlf = text.contains("\r\n") && !text.replace("\r\n", "").contains(['\r', '\n']);
        Source {
            text: clipboard::with_lf_line_breaks(text),
            bom,
            crlf,
        }
    }

    /// `translation` with this source's byte order mark and line breaks.
    fn dressed(&self, translation: String) -> String {
        let mut dressed = if self.crlf {
            translation.replace('\n', "\r\n")
        } else {
            translation
        };
        if self.bom {
            dressed.insert(0, BOM);
        }
        dressed
    }
}

/// The app's directories, where Tauri's path resolver puts them.
struct Dirs {
    data: PathBuf,
    log: PathBuf,
}

impl Dirs {
    fn of_app() -> Result<Dirs, String> {
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
                .ok_or_else(|| format!("{name} is not set"))
        };
        if cfg!(windows) {
            Ok(Dirs {
                data: var("APPDATA")?.join(IDENTIFIER),
                log: var("LOCALAPPDATA")?.join(IDENTIFIER).join("logs"),
            })
        } else {
            let library = var("HOME")?.join("Library");
            Ok(Dirs {
                data: library.join("Application Support").join(IDENTIFIER),
                log: library.join("Logs").join(IDENTIFIER),
            })
        }
    }
}

/// The format `text` is read as: the one asked for, or else the one `file`'s extension names, or
/// else the one the text looks like (doc-1 §7.2). The extension goes first because a file states
/// what it is: broken JSON is then refused rather than translated as plain text.
fn format_of(asked: Option<&'static str>, file: Option<&Path>, text: &str) -> &'static str {
    let detected = || format::detect(text);
    asked.unwrap_or_else(|| {
        let extension = file
            .and_then(Path::extension)
            .map(|ext| ext.to_string_lossy().to_ascii_lowercase());
        match extension.as_deref() {
            Some("md" | "markdown") => "markdown",
            // i18n tools also name ARB files .json.
            Some("json") if detected() == "arb" => "arb",
            Some("json") => "json",
            Some("arb") => "arb",
            Some("strings") => "strings",
            Some("html" | "htm") => "html",
            Some("txt") => "text",
            _ => detected(),
        }
    })
}

/// How far the translation is, on one line of the standard error that is wiped at the end: a long
/// document takes minutes, and the translation is written only once it is complete. Shown only on a
/// terminal, so what a script captures holds nothing but errors.
struct Progress {
    shown: bool,
}

impl Progress {
    const WIDTH: usize = 40;

    fn new() -> Progress {
        Progress {
            shown: io::stderr().is_terminal(),
        }
    }

    fn show(&self, text: &str) {
        if self.shown {
            // Padded rather than cleared with an escape sequence, which older Windows consoles
            // print as it is.
            let _ = write!(io::stderr(), "\r{text:<width$}\r", width = Self::WIDTH);
        }
    }
}

impl Drop for Progress {
    fn drop(&mut self) {
        self.show("");
    }
}

/// Ends the engine however the translation went: a process that outlives the CLI would keep the
/// model's memory.
struct Running(Engine);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.shutdown();
    }
}

fn translate_text(
    text: &str,
    args: &Args,
    settings: &Settings,
    dirs: &Dirs,
) -> Result<String, String> {
    let file = match &args.input {
        Input::File(path) => Some(path.as_path()),
        Input::Stdin | Input::Unnamed => None,
    };
    let format = document::Format::from_name(
        format_of(args.format, file, text),
        settings.untranslated_keys.clone(),
    )
    .expect("every name format_of gives is a format");
    let languages = language::for_prompt(
        args.from,
        args.to,
        language::detect(text),
        (&settings.first_language, &settings.second_language),
    );

    let engine = Running(start_engine(settings, dirs)?);
    let progress = Progress::new();
    progress.show("loading the model...");
    let lease = engine.0.acquire().map_err(|err| {
        format!(
            "{err}\nThe engine's log is {}",
            log_path(&dirs.log).display()
        )
    })?;
    // Nothing stops it: Ctrl+C ends the process and the engine alike.
    let cancel = Translator::default().begin();
    let mut model = translate::EngineModel {
        port: lease.port(),
        api_key: lease.api_key(),
        cancel: &cancel,
    };
    let mut translation = String::new();
    document::translate(
        &mut model,
        text,
        &format,
        languages,
        // 翻訳メモリ stays the app's: the CLI has nowhere to show which parts came from it, nor a way
        // to translate one again (doc-1 §15).
        |_| None,
        |update| {
            match update {
                document::Update::Append(text) => translation.push_str(text),
                document::Update::Replace(text) => text.clone_into(&mut translation),
            }
            progress.show(&format!("translating... {} bytes", translation.len()));
        },
    )?;
    Ok(translation)
}

fn log_path(dir: &Path) -> PathBuf {
    dir.join("llama-server-cli.log")
}

fn start_engine(settings: &Settings, dirs: &Dirs) -> Result<Engine, String> {
    let models = dirs.data.join("models");
    let model =
        engine::choose_model(&models, settings.model.as_deref()).map_err(|err| {
            match err.kind() {
                io::ErrorKind::NotFound => format!(
                    "no model in {}\nOpen tiny-translator and get one with 設定 → モデルを入手 \
                     (Settings → Get the model), or put a PLaMo 3 Translate GGUF there.",
                    models.display()
                ),
                _ => format!("could not look for a model in {}: {err}", models.display()),
            }
        })?;
    let program = sidecar().map_err(|err| format!("could not find the engine: {err}"))?;
    let _ = fs::create_dir_all(&dirs.log);
    let log = log_path(&dirs.log);

    engine::kill_orphans(&dirs.data, &program);
    let pid_file = engine::cli_pid_file(&dirs.data, std::process::id());
    let spawn: engine::Spawn = Box::new(move |port, api_key| {
        let log = File::create(&log)?;
        // Not `windowless`, which would take the engine off this console: sharing it is what lets
        // Ctrl+C end the engine along with the CLI.
        let child = Command::new(&program)
            .args(engine::server_args(&model, port))
            .env(engine::API_KEY_ENV, api_key)
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        Ok(engine::Spawned {
            child,
            model: String::new(),
        })
    });
    Ok(Engine::new(spawn, Box::new(|_| {}), Some(pid_file)))
}

/// llama-server beside the CLI's own executable, reached through a symbolic link in a directory on
/// PATH as well.
fn sidecar() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    // Windows is left out: its canonical paths start with `\\?\`, and there the install folder goes
    // on PATH instead of a link.
    let exe = if cfg!(unix) { exe.canonicalize()? } else { exe };
    Ok(engine::sidecar_beside(&exe))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> Result<Invocation, String> {
        parse(args.iter().map(OsString::from))
    }

    fn arguments(args: &[&str]) -> Args {
        match parsed(args) {
            Ok(Invocation::Translate(args)) => args,
            other => panic!("not a translation: {other:?}"),
        }
    }

    #[test]
    fn the_options_are_read_in_either_spelling_and_around_the_file() {
        let expected = Args {
            input: Input::File("README.md".into()),
            output: Some("README.ja.md".into()),
            to: Some("ja"),
            from: Some("en"),
            format: Some("markdown"),
        };
        for args in [
            "-t ja -f en --format markdown -o README.ja.md README.md",
            "README.md --to=JA --from=en --format=markdown --output=README.ja.md",
        ] {
            let args: Vec<&str> = args.split(' ').collect();
            assert_eq!(arguments(&args), expected);
        }
    }

    #[test]
    fn what_is_left_out_is_left_to_the_app() {
        assert_eq!(
            arguments(&[]),
            Args {
                input: Input::Unnamed,
                output: None,
                to: None,
                from: None,
                format: None,
            }
        );
        assert_eq!(arguments(&["-"]).input, Input::Stdin);
        assert_eq!(arguments(&["--format", "auto"]).format, None);
        assert_eq!(arguments(&["--", "-t"]).input, Input::File("-t".into()));
    }

    #[test]
    fn mistaken_arguments_are_refused() {
        for (args, reason) in [
            (vec!["--to", "klingon"], "unknown language 'klingon'"),
            (vec!["--format", "yaml"], "unknown format 'yaml'"),
            (vec!["--to"], "'--to' needs a value"),
            (vec!["--to="], "'--to' needs a value"),
            (vec!["--into", "ja"], "unknown option '--into'"),
            (vec!["a.md", "b.md"], "more than one FILE"),
        ] {
            assert_eq!(parsed(&args), Err(reason.to_owned()));
        }
    }

    #[test]
    fn help_and_version_go_before_everything_else() {
        assert_eq!(parsed(&["a.md", "--help"]), Ok(Invocation::Help));
        assert_eq!(parsed(&["-V"]), Ok(Invocation::Version));
    }

    #[test]
    fn a_file_keeps_its_line_breaks_and_byte_order_mark() {
        let source = Source::new("\u{FEFF}# One\r\n\r\nTwo\r\n".into());
        assert_eq!(source.text, "# One\n\nTwo\n");
        assert_eq!(
            source.dressed("# 1\n\n2\n".into()),
            "\u{FEFF}# 1\r\n\r\n2\r\n"
        );
        let source = Source::new("One\nTwo\n".into());
        assert_eq!(source.dressed("1\n2\n".into()), "1\n2\n");
    }

    #[test]
    fn a_written_file_replaces_the_one_there_and_leaves_nothing_else() {
        let dir = std::env::temp_dir().join(format!("tiny-translator-out-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("document.md");
        write_whole(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        write_whole(&path, b"replaced").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"replaced");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_write_that_fails_leaves_the_file_that_was_there() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("tiny-translator-full-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("document.md");
        fs::write(&path, "original").unwrap();
        // Stands in for a full disk: nothing new can be made in the directory.
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o500)).unwrap();
        assert!(write_whole(&path, b"new").is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "original");
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_and_the_permissions_survive_a_write() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("tiny-translator-link-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let (file, link) = (dir.join("document.md"), dir.join("link.md"));
        fs::write(&file, "original").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
        std::os::unix::fs::symlink(&file, &link).unwrap();
        write_whole(&link, b"new").unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&file).unwrap(), "new");
        let mode = fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o640);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn mixed_line_breaks_become_lf() {
        for text in ["One\r\nTwo\n", "One\r\nTwo\r"] {
            let source = Source::new(text.into());
            assert_eq!(source.text, "One\nTwo\n");
            assert!(!source.crlf);
        }
    }

    #[test]
    fn the_format_goes_by_the_option_then_the_extension_then_the_text() {
        let file = |name: &'static str| Some(Path::new(name));
        assert_eq!(format_of(Some("text"), file("a.md"), "# A"), "text");
        assert_eq!(format_of(None, file("a.MD"), "plain"), "markdown");
        assert_eq!(format_of(None, file("a.json"), "{ broken"), "json");
        assert_eq!(
            format_of(None, file("a.json"), r#"{"@@locale":"en"}"#),
            "arb"
        );
        assert_eq!(format_of(None, file("a.txt"), "# A"), "text");
        assert_eq!(format_of(None, file("LICENSE"), "# A"), "markdown");
        assert_eq!(format_of(None, None, r#"{"a":"b"}"#), "json");
        for name in FORMATS {
            assert!(document::Format::from_name(name, Vec::new()).is_some());
        }
    }

    #[test]
    fn the_directories_are_the_ones_tauri_names_after_the_identifier() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(config["identifier"], IDENTIFIER);
    }
}
