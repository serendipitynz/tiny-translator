mod background;
mod cli;
mod clipboard;
mod display_language;
mod document;
mod double_copy;
mod download;
mod engine;
#[cfg(target_os = "windows")]
mod foreground;
mod format;
mod history;
mod html;
mod json;
mod language;
mod markdown;
#[cfg(target_os = "macos")]
mod menu;
mod placeholders;
mod repetition;
mod settings;
mod settings_window;
mod strings;
mod tags;
mod translate;
mod units;
mod update;
mod values;

use std::cell::RefCell;
use std::fs::{self, File};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use clipboard::LaunchMemory;
use engine::{Engine, EngineState, Status};
use history::History;
use language::Languages;
use serde_json::{Value, json};
use settings::{FileState, Settings};
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_updater::UpdaterExt;
use tauri_plugin_window_state::StateFlags;
use translate::{Outcome, Translator};
use update::{Phase, Updates};

/// The label tauri.conf.json gives the main window.
const MAIN_WINDOW: &str = "main";

/// Carries every change of the translation engine's state to the screen, as [`status_payload`].
const ENGINE_STATE_EVENT: &str = "engine-state";

/// Tells the screen the app was launched again while running, to do 起動時のクリップボード翻訳
/// once more (doc-1 §5).
const LAUNCHED_AGAIN_EVENT: &str = "launched-again";

/// Tells the screen what a double copy brought (doc-1 §6.5), as [`double_copied`] gives it.
const DOUBLE_COPY_EVENT: &str = "double-copy";

/// Carries every change of the update's phase to the screen, as [`update::payload`].
const UPDATE_STATE_EVENT: &str = "update-state";

/// Carries the settings in effect to every window whenever they change, as `settings::to_value`
/// gives them: the main window translates with them, and the settings window follows the Cmd+Q
/// notice's 今後表示しない (doc-1 §5.1).
const SETTINGS_CHANGED_EVENT: &str = "settings-changed";

/// Carries the language every window's words are to be in, as [`display_language`] gives it,
/// whenever the settings are saved.
const DISPLAY_LANGUAGE_EVENT: &str = "display-language";

/// How long asking for a newer version may take. Without network the request fails at once; this
/// bounds a network that takes the request and never answers.
const UPDATE_CHECK_TIMEOUT: Duration = Duration::from_secs(30);

/// How long downloading the update may take as a whole: the plugin applies its timeout to the
/// entire transfer, and the check's 30 seconds would cut off a 20 MB download on a slow line.
const UPDATE_DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// How often the download's progress goes to the screen, rather than once for every chunk.
const UPDATE_PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

/// The CLI's whole run (`src/bin/tiny-translator-cli.rs`).
pub fn run_cli() -> std::process::ExitCode {
    cli::run()
}

pub fn run() {
    let builder = tauri::Builder::default()
        // First, so a second launch hands over to the running app before anything else starts.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            launched_again(app);
        }))
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|window, event| {
            background::on_window_event(window, event);
            settings_window::on_window_event(window, event);
        });
    #[cfg(target_os = "macos")]
    let builder = builder.menu(menu::build).on_menu_event(menu::on_menu_event);
    builder
        .setup(|app| {
            #[cfg(target_os = "windows")]
            if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
                disable_browser_keys(&window);
            }
            let data_dir = app.path().app_data_dir()?;
            fs::create_dir_all(&data_dir)?;
            let settings = Arc::new(SettingsStore::load(&data_dir));
            let engine = start_engine(app.handle(), Arc::clone(&settings))?;
            app.manage(engine);
            app.manage(settings);
            app.manage(Translator::default());
            app.manage(LastTranslation::default());
            app.manage(LaunchMemory::new(data_dir.join("launch-clipboard")));
            app.manage(Arc::new(double_copy::Watch::default()));
            app.manage(open_history(&data_dir));
            app.manage(Downloads::default());
            app.manage(Updates::new(&data_dir));
            background::show_tray(
                app.handle(),
                app.state::<Arc<SettingsStore>>().get().run_in_background,
            );
            watch_double_copies(
                app.handle(),
                app.state::<Arc<SettingsStore>>().get().double_copy,
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            engine_state,
            detect_language,
            detect_format,
            translate,
            retranslate,
            stop_translation,
            launch_clipboard,
            paste_clipboard,
            copy_text,
            history_search,
            history_count,
            history_delete,
            history_clear,
            settings_get,
            settings_save,
            settings_open,
            cmd_q_notice_off,
            platform,
            display_language,
            models_list,
            models_catalog,
            model_download,
            model_download_cancel,
            engine_memory,
            update_state,
            update_check,
            update_install,
            update_dismiss
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| match event {
            RunEvent::Exit => {
                app.state::<Downloads>().cancel();
                app.state::<Engine>().shutdown();
            }
            // Opening the app from Finder, the Dock or Spotlight while it runs does not start a
            // second process on macOS — the running one is asked to reopen instead.
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => launched_again(app),
            _ => {}
        });
}

/// Turns off WebView2's browser keys: F5 and Ctrl+R reload, Ctrl+P prints, Ctrl+F and F3 find, F12
/// opens DevTools (TASK-27). A reload discards the source text and a translation in progress, and
/// none of these exist in WKWebView. Editing keys stay. The keys are not listed and stopped one by
/// one in the screen's keydown, because WebView2 documents its set as open-ended.
#[cfg(target_os = "windows")]
fn disable_browser_keys(window: &tauri::WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings3;
    use windows_core::Interface;

    let result = window.with_webview(|webview| {
        // SAFETY: the controller is this window's own, and `with_webview` runs this on the main
        // thread, where WebView2 has to be called.
        let set = unsafe {
            webview
                .controller()
                .CoreWebView2()
                .and_then(|core| core.Settings())
                .and_then(|settings| settings.cast::<ICoreWebView2Settings3>())
                .and_then(|settings| settings.SetAreBrowserAcceleratorKeysEnabled(false))
        };
        if let Err(err) = set {
            eprintln!("could not turn off WebView2's browser keys: {err}");
        }
    });
    if let Err(err) = result {
        eprintln!(
            "could not reach the {} webview to turn off its browser keys: {err}",
            window.label()
        );
    }
}

fn launched_again(app: &AppHandle) {
    bring_up(app);
    let _ = app.emit(LAUNCHED_AGAIN_EVENT, ());
}

/// Shows the main window in front, as a second launch does.
fn bring_up(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        // Hidden while the app ran in the background, which released the engine: started before
        // the window is back, as at launch (doc-1 §5).
        if !window.is_visible().unwrap_or(true) {
            app.state::<Engine>().start();
            background::return_to_dock(app);
            settings_window::show_with_main(app);
        }
        let _ = window.unminimize();
        let _ = window.show();
        focus(&window);
    }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn focus(window: &tauri::WebviewWindow) {
    let _ = window.set_focus();
}

/// Not `set_focus`, which presses Alt in the app in front (foreground.rs).
#[cfg(target_os = "windows")]
pub(crate) fn focus(window: &tauri::WebviewWindow) {
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = hwnd.0 as usize;
    // Queued behind the `show` before it, which a thread other than the main one only queues too.
    let _ = window.run_on_main_thread(move || foreground::bring_to_front(hwnd));
}

/// What a double copy asks of the app: the clipboard's text, and the main window in front.
struct DoubleCopyHost(AppHandle);

impl double_copy::Host for DoubleCopyHost {
    fn app_in_front(&self) -> bool {
        [MAIN_WINDOW, settings_window::SETTINGS_WINDOW]
            .into_iter()
            .filter_map(|label| self.0.get_webview_window(label))
            .any(|window| window.is_focused().unwrap_or(false))
    }

    fn double_copied(&self) {
        double_copied(&self.0);
    }
}

fn watch_double_copies(app: &AppHandle, on: bool) {
    app.state::<Arc<double_copy::Watch>>()
        .set(on, DoubleCopyHost(app.clone()));
}

/// Brings the window up with what a double copy brought (doc-1 §6.5): `["text", text]` to
/// translate, even when it is the text translated last, or `["not-allowed", null]` when reading
/// would make macOS ask the user (2026-12-09 owner decision: read only as 起動時のクリップボード翻訳
/// reads). A clipboard without text leaves the window where it is.
fn double_copied(app: &AppHandle) {
    if !clipboard::readable_without_asking() {
        bring_up(app);
        let _ = app.emit(DOUBLE_COPY_EVENT, ("not-allowed", None::<String>));
        return;
    }
    let Some(text) = read_clipboard(app).filter(|text| !text.trim().is_empty()) else {
        return;
    };
    // So that the next launch does not translate it once more.
    app.state::<LaunchMemory>().take(&text);
    bring_up(app);
    let _ = app.emit(DOUBLE_COPY_EVENT, ("text", Some(text)));
}

/// `[state, error]`: a pair rather than an object, so the crate needs no serde derive for it.
fn status_payload(status: &Status) -> (&'static str, Option<String>) {
    (status.state.as_str(), status.error.clone())
}

#[tauri::command]
fn engine_state(engine: State<'_, Engine>) -> (&'static str, Option<String>) {
    status_payload(&engine.status())
}

/// The source language of `text` as PLaMo's language code, `"zh"` for Chinese, or `None` when the
/// app leaves it undecided (doc-1 §6.1).
#[tauri::command]
fn detect_language(text: String) -> Option<&'static str> {
    language::detect(&text)
}

/// The format `text` is read as when the screen leaves it to the app (doc-1 §7.2): `"json"`,
/// `"arb"`, `"strings"`, `"html"`, `"markdown"` or `"text"`.
#[tauri::command]
fn detect_format(text: String) -> &'static str {
    format::detect(&text)
}

/// Translates `text`, read as `format` (`"text"`, `"markdown"`, `"json"`, `"arb"`, `"strings"` or
/// `"html"`), into `target` 翻訳単位 by 翻訳単位 (doc-1 §7.1, §7.3), and answers `{ outcome, id,
/// reused }`: `"done"` or `"stopped"`, the id [`retranslate`] takes, and the 翻訳単位 that 翻訳メモリ
/// gave (doc-1 §9), each as `{ unit, original, translation }`. A stopped translation has no id and
/// names none. JSON, ARB and .strings leave the values under `untranslated_keys` (翻訳しないキー)
/// as they are, and fail when `text` cannot be read as the format. The
/// translation goes to `on_update` as it is generated, as `["append", text]` to add
/// at the end or `["replace", text]` for the whole translation so far. Waits for the engine to
/// start when it is 停止中 and a 翻訳単位 needs it, and keeps it from being released until the
/// translation ends. A finished translation is saved to 翻訳履歴.
#[tauri::command]
async fn translate(
    app: AppHandle,
    text: String,
    format: String,
    untranslated_keys: Vec<String>,
    target: String,
    source: Option<String>,
    on_update: Channel<(&'static str, String)>,
) -> Result<Value, String> {
    let request = Request {
        format: document::Format::from_name(&format, untranslated_keys)
            .ok_or_else(|| format!("unknown format: {format}"))?,
        format_name: format,
        text,
        target,
        source,
    };
    // Registered before anything waits, so a stop pressed while the engine is still loading
    // already reaches this translation.
    let cancel = app.state::<Translator>().begin();
    // The wait for the engine and the stream are blocking, and would otherwise hold one of the
    // async runtime's few threads for the whole translation.
    tauri::async_runtime::spawn_blocking(move || {
        let engine = app.state::<Engine>();
        let settings = app.state::<Arc<SettingsStore>>().get();
        let model_name = RefCell::new(expected_model(&app, &engine, &settings));
        let translated = translate_and_record(
            &mut translate::EngineOnDemand::new(&engine, &cancel, &model_name),
            &model_name,
            request,
            settings.translation_memory,
            &app.state::<HistoryState>(),
            |update| {
                let message = match update {
                    document::Update::Append(text) => ("append", text.to_owned()),
                    document::Update::Replace(text) => ("replace", text.to_owned()),
                };
                let _ = on_update.send(message);
            },
        );
        app.state::<Translator>().end(&cancel);
        Ok(match translated? {
            None => json!({ "outcome": Outcome::Stopped.as_str(), "id": null, "reused": [] }),
            Some(finished) => {
                let reused = reused(&finished.parts);
                let id = app.state::<LastTranslation>().set(finished);
                json!({ "outcome": Outcome::Done.as_str(), "id": id, "reused": reused })
            }
        })
    })
    .await
    .map_err(|err| err.to_string())?
}

/// Translates the 翻訳単位 numbered `unit` of the translation `id` again with the model, whatever
/// 翻訳メモリ holds for it (doc-1 §9). Answers `{ outcome, unit, translation }`: with `"done"`, the
/// 翻訳単位's new translation and the whole translation it now stands in, which 翻訳履歴 holds from
/// then on too. `"stopped"` and `"incomplete"`, the latter for a translation the model cut short or
/// left as the original, change nothing. Fails when `id` is no longer the last translation.
#[tauri::command]
async fn retranslate(app: AppHandle, id: u64, unit: usize) -> Result<Value, String> {
    let cancel = app.state::<Translator>().begin();
    tauri::async_runtime::spawn_blocking(move || {
        let engine = app.state::<Engine>();
        let last = app.state::<LastTranslation>();
        let settings = app.state::<Arc<SettingsStore>>().get();
        let model_name = RefCell::new(expected_model(&app, &engine, &settings));
        let again = last.retranslate(
            &mut translate::EngineOnDemand::new(&engine, &cancel, &model_name),
            &model_name,
            id,
            unit,
            &app.state::<HistoryState>(),
        );
        app.state::<Translator>().end(&cancel);
        Ok(match again? {
            Again::Done { unit, translation } => {
                json!({ "outcome": "done", "unit": unit, "translation": translation })
            }
            Again::Stopped => json!({ "outcome": "stopped" }),
            Again::Incomplete => json!({ "outcome": "incomplete" }),
        })
    })
    .await
    .map_err(|err| err.to_string())?
}

/// The model a translation starting now goes through, for looking 翻訳メモリ up before the engine is
/// asked for: the one the engine holds, or else the one it would load. Empty when there is none,
/// which no saved 翻訳単位 matches; the engine then says why it cannot start.
fn expected_model(app: &AppHandle, engine: &Engine, settings: &Settings) -> String {
    engine
        .model()
        .or_else(|| {
            let path =
                engine::choose_model(&models_dir(app).ok()?, settings.model.as_deref()).ok()?;
            Some(path.file_name()?.to_string_lossy().into_owned())
        })
        .unwrap_or_default()
}

/// One translation the screen asked for.
#[derive(Clone)]
struct Request {
    text: String,
    /// The name the screen gave [`Request::format`] by, which the history keeps.
    format_name: String,
    format: document::Format,
    target: String,
    source: Option<String>,
}

impl Request {
    fn languages(&self) -> Languages<'_> {
        Languages {
            source: self.source.as_deref(),
            target: &self.target,
        }
    }
}

/// A translation that ran to its end.
#[derive(Clone)]
struct Finished {
    request: Request,
    parts: Vec<document::Part>,
    /// Its id in 翻訳履歴, or `None` when it could not be saved.
    entry: Option<i64>,
}

/// Translates `request` through `model`, which loaded the model named `model_name`, and saves it
/// to 翻訳履歴 once it is done. A stopped or failed translation is not saved (doc-1 §9); a stopped
/// one is `None`. With `use_memory`, a 翻訳単位 that 翻訳メモリ has a translation for takes that one.
fn translate_and_record(
    model: &mut impl document::Model,
    model_name: &RefCell<String>,
    request: Request,
    use_memory: bool,
    history: &HistoryState,
    emit: impl FnMut(document::Update<'_>),
) -> Result<Option<Finished>, String> {
    let recall = |unit: &document::Unit<'_>| {
        if !use_memory {
            return None;
        }
        history.recall(
            &history::Wanted {
                original: unit.original,
                target_lang: &request.target,
                format: &request.format_name,
                model: &model_name.borrow(),
                source_lang: request.source.as_deref(),
            },
            &unit.lines,
        )
    };
    let translated = document::translate(
        model,
        &request.text,
        &request.format,
        request.languages(),
        recall,
        emit,
    )?;
    if translated.outcome == Outcome::Stopped {
        return Ok(None);
    }
    // Only what the model translated here: a 翻訳単位 taken from 翻訳メモリ stays with the translation
    // it came from, so deleting that one is enough to have it used no more.
    let units: Vec<_> = units(&translated.parts)
        .filter(|unit| unit.made == document::Made::ByModel)
        .map(unit_record)
        .collect();
    let entry = history.save(
        &history::Record {
            source_text: &request.text,
            translation: &document::whole(&translated.parts),
            source_lang: request.source.as_deref(),
            target_lang: &request.target,
            format: &request.format_name,
            model: &model_name.borrow(),
            created_at: now_millis(),
        },
        &units,
    );
    Ok(Some(Finished {
        parts: translated.parts,
        entry,
        request,
    }))
}

fn units(parts: &[document::Part]) -> impl Iterator<Item = &document::TranslatedUnit> {
    parts.iter().filter_map(|part| match part {
        document::Part::Unit(unit) => Some(unit),
        document::Part::Kept(_) => None,
    })
}

fn unit_record(unit: &document::TranslatedUnit) -> history::Unit<'_> {
    history::Unit {
        original: &unit.original,
        translation: &unit.translation,
        lines: &unit.lines,
    }
}

/// The 翻訳単位 that 翻訳メモリ gave, as the screen lists them.
fn reused(parts: &[document::Part]) -> Vec<Value> {
    units(parts)
        .enumerate()
        .filter(|(_, unit)| unit.made == document::Made::Earlier)
        .map(|(nth, unit)| {
            json!({
                "unit": nth,
                "original": unit.original,
                "translation": unit.translation,
            })
        })
        .collect()
}

/// The translation finished last, kept so that one 翻訳単位 of it can be translated again, with the
/// id the screen names it by.
#[derive(Default)]
struct LastTranslation(Mutex<(u64, Option<Finished>)>);

/// How translating one 翻訳単位 again ended.
#[derive(Debug, PartialEq, Eq)]
enum Again {
    Done { unit: String, translation: String },
    Stopped,
    Incomplete,
}

impl LastTranslation {
    fn lock(&self) -> MutexGuard<'_, (u64, Option<Finished>)> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn set(&self, finished: Finished) -> u64 {
        let mut last = self.lock();
        last.0 += 1;
        last.1 = Some(finished);
        last.0
    }

    /// The translation `id` names, unless a newer one has taken its place.
    fn get(&self, id: u64) -> Option<Finished> {
        let last = self.lock();
        last.1.clone().filter(|_| last.0 == id)
    }

    /// [`retranslate`], through `model`, which loaded the model named `model_name`.
    fn retranslate(
        &self,
        model: &mut impl document::Model,
        model_name: &RefCell<String>,
        id: u64,
        nth: usize,
        history: &HistoryState,
    ) -> Result<Again, String> {
        let gone = "the translation has been replaced by a newer one";
        let Finished {
            request,
            mut parts,
            entry,
        } = self.get(id).ok_or(gone)?;
        let unit = document::retranslate(
            model,
            &request.text,
            &request.format,
            request.languages(),
            &parts,
            nth,
        )?;
        let Some(unit) = unit else {
            return Ok(Again::Stopped);
        };
        if unit.made != document::Made::ByModel {
            return Ok(Again::Incomplete);
        }
        let place = parts
            .iter_mut()
            .filter_map(|part| match part {
                document::Part::Unit(unit) => Some(unit),
                document::Part::Kept(_) => None,
            })
            .nth(nth)
            .ok_or("there is no such part of the translation")?;
        *place = unit.clone();
        let translation = document::whole(&parts);
        {
            let mut last = self.lock();
            if last.0 != id {
                return Err(gone.into());
            }
            last.1 = Some(Finished {
                request,
                parts,
                entry,
            });
        }
        if let Some(entry) = entry {
            history.replace_unit(entry, &translation, &unit, &model_name.borrow());
        }
        Ok(Again::Done {
            unit: unit.translation,
            translation,
        })
    }
}

/// 翻訳履歴, or why it could not be opened. The app runs on without it: a history it cannot read
/// is no reason to stop translating.
struct HistoryState(Mutex<Result<History, String>>);

impl HistoryState {
    fn lock(&self) -> MutexGuard<'_, Result<History, String>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn with<T>(&self, act: impl FnOnce(&mut History) -> rusqlite::Result<T>) -> Result<T, String> {
        match &mut *self.lock() {
            Ok(history) => act(history).map_err(|err| err.to_string()),
            Err(reason) => Err(format!("the history is unavailable: {reason}")),
        }
    }

    /// Saves a finished translation and answers its id. A failure leaves the translation itself
    /// done, so it is only logged.
    fn save(&self, record: &history::Record<'_>, units: &[history::Unit<'_>]) -> Option<i64> {
        self.with(|history| history.save(record, units))
            .inspect_err(|err| eprintln!("could not save the translation to the history: {err}"))
            .ok()
    }

    /// The translation 翻訳メモリ has for `wanted`, written so that it can stand where `lines` says.
    /// A failure leaves the 翻訳単位 to the model.
    fn recall(&self, wanted: &history::Wanted<'_>, lines: &document::Lines) -> Option<String> {
        self.with(|history| {
            history.recall(wanted, |name, translation| lines.accept(name, translation))
        })
        .inspect_err(|err| eprintln!("could not look an earlier translation up: {err}"))
        .ok()
        .flatten()
    }

    /// Saves a 翻訳単位 translated again in the translation `id`. A failure is only logged, as
    /// [`HistoryState::save`]'s is.
    fn replace_unit(
        &self,
        id: i64,
        translation: &str,
        unit: &document::TranslatedUnit,
        model: &str,
    ) {
        let unit = unit_record(unit);
        if let Err(err) = self.with(|history| history.replace_unit(id, translation, &unit, model)) {
            eprintln!("could not save the new translation to the history: {err}");
        }
    }
}

fn open_history(data_dir: &std::path::Path) -> HistoryState {
    let path = data_dir.join("history.sqlite3");
    let history = fs::create_dir_all(data_dir)
        .map_err(|err| err.to_string())
        .and_then(|()| History::open(&path, history::DEFAULT_LIMIT));
    if let Err(reason) = &history {
        eprintln!("could not open the history at {}: {reason}", path.display());
    }
    HistoryState(Mutex::new(history))
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

/// The translations in 翻訳履歴 that contain every whitespace-separated term of `query` in their
/// source or translation, newest first; every translation for a blank `query` (doc-1 §9). Each
/// one is `{ id, sourceText, translation, sourceLang, targetLang, format, model, createdAt }`,
/// `sourceLang` being null for 判定なし and `createdAt` milliseconds since the Unix epoch.
#[tauri::command]
fn history_search(history: State<'_, HistoryState>, query: String) -> Result<Vec<Value>, String> {
    let entries = history.with(|history| history.search(&query))?;
    Ok(entries
        .into_iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "sourceText": entry.source_text,
                "translation": entry.translation,
                "sourceLang": entry.source_lang,
                "targetLang": entry.target_lang,
                "format": entry.format,
                "model": entry.model,
                "createdAt": entry.created_at,
            })
        })
        .collect())
}

/// How many translations 翻訳履歴 holds, so deleting them all can say how many go.
#[tauri::command]
fn history_count(history: State<'_, HistoryState>) -> Result<u32, String> {
    history.with(|history| history.count())
}

/// Deletes one translation from 翻訳履歴; `false` when it was already gone.
#[tauri::command]
fn history_delete(history: State<'_, HistoryState>, id: i64) -> Result<bool, String> {
    history.with(|history| history.delete(id))
}

#[tauri::command]
fn history_clear(history: State<'_, HistoryState>) -> Result<(), String> {
    history.with(|history| history.clear())
}

/// The settings, and how their file stood, read at launch and changed by the settings screen. Held
/// apart from the engine because the engine's [`engine::Spawn`] reads the chosen model on every
/// start.
struct SettingsStore {
    path: PathBuf,
    current: Mutex<(Settings, FileState)>,
}

impl SettingsStore {
    fn load(data_dir: &std::path::Path) -> SettingsStore {
        let path = data_dir.join("settings.json");
        let loaded = settings::load(&path, now_millis());
        if let FileState::MovedAside { to, reason } = &loaded.1 {
            eprintln!(
                "could not read the settings ({reason}); moved them to {}",
                to.display()
            );
        } else if let Some(reason) = loaded.1.write_blocker() {
            eprintln!("the settings will not be saved: {reason}");
        }
        SettingsStore {
            path,
            current: Mutex::new(loaded),
        }
    }

    fn lock(&self) -> MutexGuard<'_, (Settings, FileState)> {
        self.current
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn get(&self) -> Settings {
        self.lock().0.clone()
    }
}

/// 自動解放までの時間 as the engine takes it: 0 minutes never releases (doc-1 §4.5).
fn idle_release(minutes: u32) -> Option<Duration> {
    (minutes > 0).then(|| Duration::from_secs(u64::from(minutes) * 60))
}

/// `{ settings, file }`: the settings as `settings::to_value` gives them, and how their file
/// stands — `{ state: "read" | "missing" }`, `{ state: "moved", path, reason }` for a file that
/// could not be read and was moved aside, `{ state: "unmovable", reason }` or `{ state: "newer",
/// version }` for one that is not written.
#[tauri::command]
fn settings_get(store: State<'_, Arc<SettingsStore>>) -> Value {
    let current = store.lock();
    let file = match &current.1 {
        FileState::Read => json!({ "state": "read" }),
        FileState::Missing => json!({ "state": "missing" }),
        FileState::MovedAside { to, reason } => {
            json!({ "state": "moved", "path": to.to_string_lossy(), "reason": reason })
        }
        FileState::Unmovable { reason } => json!({ "state": "unmovable", "reason": reason }),
        FileState::Newer { version } => json!({ "state": "newer", "version": version }),
    };
    json!({ "settings": settings::to_value(&current.0), "file": file })
}

/// The OS the app runs on, as `std::env::consts::OS` names it, for the settings only one OS has.
#[tauri::command]
fn platform() -> &'static str {
    std::env::consts::OS
}

/// The language of the app's words, "ja" or "en" (doc-1 §8.6). Read before the screen is drawn.
#[tauri::command]
fn display_language(store: State<'_, Arc<SettingsStore>>) -> &'static str {
    store.get().display_language.language().code()
}

/// Puts `settings` into effect at once and saves them. They stay in effect for this launch even
/// when they cannot be saved (snz-design doc-7 §5.3); the error says why they were not.
#[tauri::command]
fn settings_save(
    app: AppHandle,
    store: State<'_, Arc<SettingsStore>>,
    engine: State<'_, Engine>,
    settings: Value,
) -> Result<(), String> {
    let settings = settings::from_value(&settings)?;
    let run_in_background = settings.run_in_background;
    let double_copy = settings.double_copy;
    let language = settings.display_language.language();
    // Ahead of everything the save makes a window say, which is then in the language chosen.
    let _ = app.emit(DISPLAY_LANGUAGE_EVENT, language.code());
    let _ = app.emit(SETTINGS_CHANGED_EVENT, settings::to_value(&settings));
    let applied = apply_settings(&store, &engine, settings);
    // Whether or not they were saved, the settings are in effect.
    background::show_tray(&app, run_in_background);
    background::follow_language(&app, language);
    settings_window::follow_language(&app, language);
    watch_double_copies(&app, double_copy);
    applied
}

/// Opens the settings window, or brings the one already open to the front (doc-1 §8.5). Async, so
/// it runs off the main thread: building a window from a synchronous command deadlocks on Windows.
#[tauri::command]
async fn settings_open(app: AppHandle) -> Result<(), String> {
    settings_window::open(&app).map_err(|err| err.to_string())
}

/// [`settings_save`] once the screen's value is read.
fn apply_settings(
    store: &SettingsStore,
    engine: &Engine,
    settings: Settings,
) -> Result<(), String> {
    // The lock is let go before the engine is touched: a reload spawns the engine at once, and the
    // spawn reads the chosen model from this same store.
    let (model_changed, write_blocker) = {
        let mut current = store.lock();
        let model_changed = current.0.model != settings.model;
        current.0 = settings.clone();
        (model_changed, current.1.write_blocker())
    };
    engine.set_idle_release(idle_release(settings.idle_release_minutes));
    if model_changed {
        engine.reload();
    }
    if let Some(reason) = write_blocker {
        return Err(reason);
    }
    settings::save(&store.path, &settings).map_err(|err| err.to_string())?;
    store.lock().1 = FileState::Read;
    Ok(())
}

/// Turns off the notice Cmd+Q shows on macOS (doc-1 §5.1), as its 今後表示しない asks, and saves
/// that alone: the settings screen's draft is not involved, so nothing else it holds is saved with
/// it. In effect for this launch even when it cannot be saved, as [`settings_save`] is.
#[tauri::command]
fn cmd_q_notice_off(app: AppHandle, store: State<'_, Arc<SettingsStore>>) -> Result<(), String> {
    let (settings, write_blocker) = {
        let mut current = store.lock();
        current.0.cmd_q_notice = false;
        (current.0.clone(), current.1.write_blocker())
    };
    let _ = app.emit(SETTINGS_CHANGED_EVENT, settings::to_value(&settings));
    if let Some(reason) = write_blocker {
        return Err(reason);
    }
    settings::save(&store.path, &settings).map_err(|err| err.to_string())?;
    store.lock().1 = FileState::Read;
    Ok(())
}

/// `{ dir, models, chosen }`: the models directory, the GGUFs in it as `{ name, bytes }` by name,
/// and the name of the one the engine loads on its next start (null when there is none).
#[tauri::command]
fn models_list(app: AppHandle, store: State<'_, Arc<SettingsStore>>) -> Result<Value, String> {
    let dir = models_dir(&app).map_err(|err| err.to_string())?;
    let models = engine::list_models(&dir).map_err(|err| err.to_string())?;
    let preferred = store.get().model;
    let chosen = engine::choose_model(&dir, preferred.as_deref())
        .ok()
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        });
    let models: Vec<Value> = models
        .into_iter()
        .map(|model| json!({ "name": model.name, "bytes": model.bytes }))
        .collect();
    Ok(json!({ "dir": dir.to_string_lossy(), "models": models, "chosen": chosen }))
}

/// The engine's memory use in bytes while it runs, or null (doc-1 §4.5's メモリ使用量の目安).
#[tauri::command]
async fn engine_memory(app: AppHandle) -> Option<u64> {
    // Off the async runtime: on macOS it waits for `ps`.
    tauri::async_runtime::spawn_blocking(move || app.state::<Engine>().memory())
        .await
        .ok()
        .flatten()
}

fn models_dir(app: &AppHandle) -> tauri::Result<PathBuf> {
    Ok(app.path().app_data_dir()?.join("models"))
}

/// The model fetch under way (doc-1 §10.4): one at a time, stopped by the screen or by app exit.
#[derive(Default)]
struct Downloads(Mutex<Option<Arc<download::Job>>>);

impl Downloads {
    fn lock(&self) -> MutexGuard<'_, Option<Arc<download::Job>>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn cancel(&self) {
        if let Some(job) = self.lock().as_ref() {
            job.cancel();
        }
    }
}

/// `{ dir, models }`: the models directory, and the models the app can fetch (doc-1 §10.4) as
/// `{ name, size, repo, bytes, present, partial }` — whether the directory already has it, and how many
/// bytes of it an earlier fetch left to resume from.
#[tauri::command]
fn models_catalog(app: AppHandle) -> Result<Value, String> {
    let dir = models_dir(&app).map_err(|err| err.to_string())?;
    let models: Vec<Value> = download::CATALOG
        .iter()
        .map(|model| {
            let partial = fs::metadata(download::part_path(&dir, model.name))
                .map(|meta| meta.len())
                .unwrap_or(0);
            json!({
                "name": model.name,
                "size": model.size,
                "repo": model.repo,
                "bytes": model.bytes,
                "present": dir.join(model.name).exists(),
                "partial": partial,
            })
        })
        .collect();
    Ok(json!({ "dir": dir.to_string_lossy(), "models": models }))
}

/// Fetches the catalog's model `name` into the models directory, sending `{ phase: "fetching" |
/// "verifying", bytes }` as it goes. Answers `"done"`, or `"cancelled"` when
/// [`model_download_cancel`] stopped it; an engine that could not start for want of a model is
/// started with the new one.
#[tauri::command]
async fn model_download(
    app: AppHandle,
    name: String,
    progress: Channel<Value>,
) -> Result<&'static str, String> {
    // Off the async runtime: it waits for curl and reads the whole file to hash it.
    tauri::async_runtime::spawn_blocking(move || {
        let model = download::catalogued(&name)
            .ok_or_else(|| format!("{name} is not a model the app can fetch"))?;
        let dir = models_dir(&app).map_err(|err| err.to_string())?;
        let downloads = app.state::<Downloads>();
        let job = {
            let mut current = downloads.lock();
            if current.is_some() {
                return Err("another model is being fetched".to_owned());
            }
            let job = Arc::new(download::Job::default());
            *current = Some(Arc::clone(&job));
            job
        };
        let outcome = download::fetch(
            &job,
            &download::Fetcher::system(),
            &model.url(),
            model.expected(),
            &dir,
            model.name,
            &mut |phase, bytes| {
                let phase = match phase {
                    download::Phase::Fetching => "fetching",
                    download::Phase::Verifying => "verifying",
                };
                let _ = progress.send(json!({ "phase": phase, "bytes": bytes }));
            },
        );
        downloads.lock().take();
        match outcome? {
            download::Outcome::Done => {
                let engine = app.state::<Engine>();
                let status = engine.status();
                if status.state == EngineState::Stopped && status.error.is_some() {
                    engine.start();
                }
                Ok("done")
            }
            download::Outcome::Cancelled => Ok("cancelled"),
        }
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
fn model_download_cancel(downloads: State<'_, Downloads>) {
    downloads.cancel();
}

/// `{ phase, version?, received?, total?, reason? }` as [`update::payload`] gives it.
#[tauri::command]
fn update_state(updates: State<'_, Updates>) -> Value {
    updates.payload()
}

fn emit_update(app: &AppHandle) {
    let _ = app.emit(UPDATE_STATE_EVENT, app.state::<Updates>().payload());
}

/// Asks the release's `latest.json` whether a newer version is published (doc-1 §14), and answers
/// `"available"` or `"none"`. A check at launch (`manual` false) answers `"skipped"` without asking
/// when the settings turned it off or the last one was less than a day ago; either kind answers
/// `"busy"` while an update is being installed.
#[tauri::command]
async fn update_check(app: AppHandle, manual: bool) -> Result<&'static str, String> {
    let updates = app.state::<Updates>();
    if !manual
        && (!app.state::<Arc<SettingsStore>>().get().update_check
            || !updates.launch_check_due(now_millis()))
    {
        return Ok("skipped");
    }
    if updates.busy() {
        return Ok("busy");
    }
    let found = updater(&app)?.check().await.map_err(|err| {
        let reason = err.to_string();
        eprintln!("could not check for an update: {reason}");
        reason
    })?;
    let available = found.is_some();
    if updates.found(found, now_millis()) {
        emit_update(&app);
    }
    Ok(if available { "available" } else { "none" })
}

fn updater(app: &AppHandle) -> Result<tauri_plugin_updater::Updater, String> {
    let handle = app.clone();
    app.updater_builder()
        .timeout(UPDATE_CHECK_TIMEOUT)
        // Windows only: the plugin starts the installer and ends the process at once, so
        // RunEvent::Exit never comes. Left running, the engine would hold llama-server.exe open in
        // the folder the installer is about to replace.
        .on_before_exit(move || {
            handle.state::<Downloads>().cancel();
            handle.state::<Engine>().shutdown();
        })
        .build()
        .map_err(|err| err.to_string())
}

/// Downloads the update the last check found, checks its signature against the key the app carries
/// and puts it in place, then restarts the app (doc-1 §14). Progress goes out as `update-state`.
/// Returns only when the update failed: on Windows the installer takes over and the app exits.
#[tauri::command]
async fn update_install(app: AppHandle) -> Result<(), String> {
    let updates = app.state::<Updates>();
    let mut update = updates.begin()?;
    emit_update(&app);
    update.timeout = Some(UPDATE_DOWNLOAD_TIMEOUT);
    let mut received = 0u64;
    let mut told = Instant::now();
    let downloaded = update
        .download(
            |chunk, total| {
                received += chunk as u64;
                if told.elapsed() >= UPDATE_PROGRESS_INTERVAL {
                    told = Instant::now();
                    updates.set_phase(Phase::Downloading { received, total });
                    emit_update(&app);
                }
            },
            || {},
        )
        .await;
    // The signature is checked inside the download: a package it does not verify never reaches
    // `install`.
    let bytes = match downloaded {
        Ok(bytes) => bytes,
        Err(err) => return update_failed(&app, &err.to_string()),
    };
    updates.set_phase(Phase::Installing);
    emit_update(&app);
    // Off the async runtime: replacing the app is file work, and on Windows the call never returns.
    let installed = tauri::async_runtime::spawn_blocking(move || update.install(bytes)).await;
    let reason = match installed {
        Ok(Ok(())) => app.restart(),
        Ok(Err(err)) => err.to_string(),
        Err(err) => err.to_string(),
    };
    // On Windows on_before_exit may already have shut the engine down for an installer that then
    // could not start; the app goes on, so translation has to as well.
    app.state::<Engine>().resume();
    update_failed(&app, &reason)
}

fn update_failed(app: &AppHandle, reason: &str) -> Result<(), String> {
    eprintln!("could not install the update: {reason}");
    app.state::<Updates>().set_phase(Phase::Failed {
        reason: reason.to_owned(),
    });
    emit_update(app);
    Err(reason.to_owned())
}

/// Sets the offered update aside: a check at launch offers it again a day later, 今すぐ確認 at once.
#[tauri::command]
fn update_dismiss(app: AppHandle) {
    app.state::<Updates>().dismiss(now_millis());
    emit_update(&app);
}

#[tauri::command]
fn stop_translation(translator: State<'_, Translator>) {
    translator.stop();
}

/// What 起動時のクリップボード翻訳 found (doc-1 §6.3): `["text", text]` to translate, `["none",
/// null]` when there is nothing new, or `["not-allowed", null]` when reading would make macOS ask
/// the user, so the clipboard was left unread.
#[tauri::command]
fn launch_clipboard(app: AppHandle) -> (&'static str, Option<String>) {
    // Turned off in the settings: as if there were nothing, with no hint about macOS's permission.
    if !app.state::<Arc<SettingsStore>>().get().launch_clipboard {
        return ("none", None);
    }
    if !clipboard::readable_without_asking() {
        return ("not-allowed", None);
    }
    match read_clipboard(&app) {
        Some(text) if app.state::<LaunchMemory>().take(&text) => ("text", Some(text)),
        _ => ("none", None),
    }
}

/// The clipboard's text for the 貼り付け button, or `None` when it holds none. Read even where
/// macOS asks the user first (doc-1 §6.3).
#[tauri::command]
async fn paste_clipboard(app: AppHandle) -> Option<String> {
    // Off the async runtime: where macOS asks, the read waits for the user's answer.
    tauri::async_runtime::spawn_blocking(move || read_clipboard(&app))
        .await
        .ok()
        .flatten()
}

/// The clipboard's text, with its lines broken as the source pane breaks them.
fn read_clipboard(app: &AppHandle) -> Option<String> {
    app.clipboard()
        .read_text()
        .ok()
        .map(clipboard::with_lf_line_breaks)
}

/// Writes the clipboard as the app's own write, which no double copy counts (doc-1 §6.5).
#[tauri::command]
fn copy_text(
    app: AppHandle,
    watch: State<'_, Arc<double_copy::Watch>>,
    text: String,
) -> Result<(), String> {
    watch
        .write(|| app.clipboard().write_text(text))
        .map_err(|err| err.to_string())
}

/// Starts the engine at app launch, so that loading overlaps the time the user takes to bring in
/// the text to translate (doc-1 §5).
fn start_engine(
    app: &AppHandle,
    settings: Arc<SettingsStore>,
) -> Result<Engine, Box<dyn std::error::Error>> {
    let data_dir = app.path().app_data_dir()?;
    let model_dir = models_dir(app)?;
    fs::create_dir_all(&model_dir)?;
    let log_dir = app.path().app_log_dir()?;
    fs::create_dir_all(&log_dir)?;
    let pid_file = data_dir.join("engine.pid");
    let program = engine::sidecar_beside(&std::env::current_exe()?);
    let idle = idle_release(settings.get().idle_release_minutes);

    engine::kill_leftover(&pid_file, &program);
    engine::kill_orphans(&data_dir, &program);

    let spawn: engine::Spawn = Box::new(move |port, api_key| {
        let model = engine::choose_model(&model_dir, settings.get().model.as_deref())?;
        // Truncated on every start: the log is for looking into the run that just went wrong.
        let log = File::create(log_dir.join("llama-server.log"))?;
        let child = engine::windowless(&program)
            .args(engine::server_args(&model, port))
            .env(engine::API_KEY_ENV, api_key)
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        // The file name alone: the full path would put the user's home directory in the history.
        let name = model.file_name().unwrap_or(model.as_os_str());
        Ok(engine::Spawned {
            child,
            model: name.to_string_lossy().into_owned(),
        })
    });
    let handle = app.clone();
    let notify: engine::Notify = Box::new(move |status| {
        let _ = handle.emit(ENGINE_STATE_EVENT, status_payload(status));
    });

    let engine = Engine::new(spawn, notify, Some(pid_file));
    engine.set_idle_release(idle);
    engine.start();
    Ok(engine)
}

#[cfg(test)]
mod tests {
    use super::*;
    use translate::Completion;

    /// A model that streams `pieces` as the translation of every prompt, then ends as `end` says.
    struct Fake {
        pieces: Vec<&'static str>,
        end: Result<Completion, String>,
        stopped: bool,
    }

    impl document::Model for Fake {
        fn tokens(&mut self, text: &str) -> Result<usize, String> {
            Ok(text.chars().count())
        }

        fn complete(
            &mut self,
            _prompt: &str,
            on_piece: &mut dyn FnMut(&str) -> bool,
        ) -> Result<Completion, String> {
            for piece in &self.pieces {
                if !on_piece(piece) {
                    return Ok(Completion::Cut);
                }
            }
            self.end.clone()
        }

        fn stopped(&self) -> bool {
            self.stopped
        }
    }

    fn request() -> Request {
        Request {
            text: "Good morning.".into(),
            format_name: "text".into(),
            format: document::Format::Text,
            target: "Japanese".into(),
            source: Some("English".into()),
        }
    }

    fn empty_history() -> HistoryState {
        HistoryState(Mutex::new(Ok(History::in_memory(history::DEFAULT_LIMIT))))
    }

    fn saved(history: &HistoryState) -> Vec<history::Entry> {
        history.with(|history| history.search("")).unwrap()
    }

    fn run(end: Result<Completion, String>, history: &HistoryState) -> Result<Outcome, String> {
        let mut model = Fake {
            pieces: vec!["おはよう", "ございます。"],
            end,
            stopped: false,
        };
        let finished = finish(&mut model, request(), true, history)?;
        Ok(finished.map_or(Outcome::Stopped, |_| Outcome::Done))
    }

    fn finish(
        model: &mut Fake,
        request: Request,
        use_memory: bool,
        history: &HistoryState,
    ) -> Result<Option<Finished>, String> {
        let name = RefCell::new("model.gguf".to_owned());
        translate_and_record(model, &name, request, use_memory, history, |_| {})
    }

    fn saying(translation: &'static str) -> Fake {
        Fake {
            pieces: vec![translation],
            end: Ok(Completion::Done),
            stopped: false,
        }
    }

    /// A model that must not be asked.
    fn unasked() -> Fake {
        Fake {
            pieces: Vec::new(),
            end: Err("the model was asked".into()),
            stopped: false,
        }
    }

    fn text_of(finished: &Finished) -> String {
        document::whole(&finished.parts)
    }

    #[test]
    fn a_text_translated_before_does_not_go_to_the_model() {
        let history = empty_history();
        finish(&mut saying("おはよう。"), request(), true, &history).unwrap();
        let again = finish(&mut unasked(), request(), true, &history).unwrap();
        let again = again.unwrap();
        assert_eq!(text_of(&again), "おはよう。");
        assert_eq!(
            reused(&again.parts),
            [json!({ "unit": 0, "original": "Good morning.", "translation": "おはよう。" })]
        );
        assert!(finish(&mut unasked(), request(), false, &history).is_err());

        let mut stopped = Fake {
            stopped: true,
            ..unasked()
        };
        let before = saved(&history).len();
        assert!(
            finish(&mut stopped, request(), true, &history)
                .unwrap()
                .is_none()
        );
        assert_eq!(saved(&history).len(), before);
    }

    #[test]
    fn an_earlier_translation_is_not_used_once_the_one_it_came_from_is_deleted() {
        let history = empty_history();
        let first = finish(&mut saying("おはよう。"), request(), true, &history).unwrap();
        // This one took its translation from the first, and must not keep it in use.
        finish(&mut unasked(), request(), true, &history).unwrap();
        let first = first.unwrap().entry.unwrap();
        history.with(|history| history.delete(first)).unwrap();
        assert!(finish(&mut unasked(), request(), true, &history).is_err());
        assert_eq!(saved(&history).len(), 1);
    }

    #[test]
    fn one_part_translated_again_changes_the_translation_the_history_and_the_memory() {
        let history = empty_history();
        let two = || Request {
            text: "Good morning.\n\nGood morning.".into(),
            ..request()
        };
        finish(&mut saying("おはよう。"), request(), true, &history).unwrap();
        let finished = finish(&mut unasked(), two(), true, &history).unwrap();
        let last = LastTranslation::default();
        let id = last.set(finished.unwrap());
        let name = RefCell::new("model.gguf".to_owned());
        let again = |model: &mut Fake, id, nth| last.retranslate(model, &name, id, nth, &history);

        assert_eq!(
            again(&mut saying("おはようございます。"), id, 1),
            Ok(Again::Done {
                unit: "おはようございます。".into(),
                translation: "おはよう。\n\nおはようございます。".into(),
            })
        );
        assert_eq!(
            saved(&history)[0].translation,
            "おはよう。\n\nおはようございます。"
        );
        let next = finish(&mut unasked(), request(), true, &history).unwrap();
        assert_eq!(text_of(&next.unwrap()), "おはようございます。");

        // The next one starts from what the last left.
        assert_eq!(
            again(&mut saying("やあ。"), id, 0),
            Ok(Again::Done {
                unit: "やあ。".into(),
                translation: "やあ。\n\nおはようございます。".into(),
            })
        );
        assert_eq!(again(&mut saying(""), id, 0), Ok(Again::Incomplete));
        let mut stopped = Fake {
            pieces: Vec::new(),
            end: Ok(Completion::Stopped),
            stopped: true,
        };
        assert_eq!(again(&mut stopped, id, 0), Ok(Again::Stopped));
        assert!(again(&mut saying("やあ。"), id + 1, 0).is_err());
        assert_eq!(
            text_of(&last.get(id).unwrap()),
            "やあ。\n\nおはようございます。"
        );
    }

    #[test]
    fn a_finished_translation_is_saved_with_what_the_screen_was_sent() {
        let history = empty_history();
        let before = now_millis();
        assert_eq!(run(Ok(Completion::Done), &history), Ok(Outcome::Done));
        let entries = saved(&history);
        assert_eq!(entries.len(), 1);
        let entry = &entries[0];
        assert_eq!(entry.source_text, "Good morning.");
        assert_eq!(entry.translation, "おはようございます。");
        assert_eq!(entry.source_lang.as_deref(), Some("English"));
        assert_eq!(entry.target_lang, "Japanese");
        assert_eq!(entry.format, "text");
        assert_eq!(entry.model, "model.gguf");
        assert!((before..=now_millis()).contains(&entry.created_at));
    }

    #[test]
    fn a_stopped_translation_is_not_saved() {
        let history = empty_history();
        assert_eq!(run(Ok(Completion::Stopped), &history), Ok(Outcome::Stopped));
        assert!(saved(&history).is_empty());
    }

    #[test]
    fn a_failed_translation_is_not_saved() {
        let history = empty_history();
        assert!(run(Err("the engine went away".into()), &history).is_err());
        assert!(saved(&history).is_empty());
    }

    #[test]
    fn a_history_that_could_not_be_opened_leaves_the_translation_done() {
        let history = HistoryState(Mutex::new(Err("unreadable".into())));
        assert_eq!(run(Ok(Completion::Done), &history), Ok(Outcome::Done));
    }

    /// The engine's spawn reads the chosen model from the store, as the app's does; saving a new
    /// model reloads a loading engine, which spawns at once.
    #[cfg(unix)]
    #[test]
    fn saving_a_new_model_reloads_the_engine_without_waiting_on_the_settings() {
        let dir =
            std::env::temp_dir().join(format!("tiny-translator-apply-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let store = Arc::new(SettingsStore::load(&dir));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (reader, models) = (Arc::clone(&store), Arc::clone(&seen));
        let engine = Engine::new(
            Box::new(move |_, _| {
                models.lock().unwrap().push(reader.get().model);
                // Never answers /health, so the engine stays 読み込み中.
                let child = std::process::Command::new("sleep").arg("60").spawn()?;
                Ok(engine::Spawned {
                    child,
                    model: "stand-in.gguf".into(),
                })
            }),
            Box::new(|_| {}),
            None,
        );
        engine.start();
        let settings = Settings {
            model: Some("other.gguf".into()),
            ..Settings::default()
        };
        let (done, finished) = std::sync::mpsc::channel();
        let (store_in, engine) = (Arc::clone(&store), Arc::new(engine));
        let engine_in = Arc::clone(&engine);
        std::thread::spawn(move || {
            let _ = done.send(apply_settings(&store_in, &engine_in, settings));
        });
        let result = finished
            .recv_timeout(Duration::from_secs(5))
            .expect("saving the settings never returned");
        assert_eq!(result, Ok(()));
        assert_eq!(*seen.lock().unwrap(), [None, Some("other.gguf".to_owned())]);
        assert_eq!(
            settings::load(&store.path, 0).0.model.as_deref(),
            Some("other.gguf")
        );
        engine.shutdown();
        fs::remove_dir_all(&dir).unwrap();
    }
}
