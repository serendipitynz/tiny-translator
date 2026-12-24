//! The settings screen's own window (doc-1 §8.5, TASK-47), apart from the main window so that
//! translating goes on while it is open. One at a time: opening it again brings that one to the
//! front, its draft untouched.
//!
//! It follows the main window rather than living on its own (2026-12-21 owner decision): hidden
//! with it while 常駐 keeps the app running, shown again with it, draft and all, and destroyed with
//! it when closing the main window ends the app. That keeps what the settings modal did inside the
//! main window, and leaves no window to hold the Dock's icon while 常駐 has taken it away.

use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, Window, WindowEvent};

use crate::display_language::Language;
use crate::{MAIN_WINDOW, SettingsStore};

pub const SETTINGS_WINDOW: &str = "settings";

/// Tells the main window the settings window has gone, so it reads the models directory again: a
/// model may have been fetched there.
const SETTINGS_CLOSED_EVENT: &str = "settings-closed";

/// Two requests close together would both find no window and build two, the second failing on the
/// label the first took.
static OPENING: Mutex<()> = Mutex::new(());

/// Brings the settings window to the front, building it the first time. Built hidden, so it shows
/// where tauri-plugin-window-state put it back (2026-12-21 owner decision) rather than jumping there.
pub fn open(app: &AppHandle) -> tauri::Result<()> {
    let _opening = OPENING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(window) = app.get_webview_window(SETTINGS_WINDOW) {
        let _ = window.unminimize();
        window.show()?;
        crate::focus(&window);
        return Ok(());
    }
    let language = app
        .state::<Arc<SettingsStore>>()
        .get()
        .display_language
        .language();
    // index.html as the main window has it: the script in its head draws the chosen colour scheme
    // before the first paint, and main.ts mounts the settings screen by this window's label.
    let window =
        WebviewWindowBuilder::new(app, SETTINGS_WINDOW, WebviewUrl::App("index.html".into()))
            .title(language.settings_title())
            .inner_size(720.0, 720.0)
            .min_inner_size(480.0, 360.0)
            .center()
            .visible(false)
            .build()?;
    #[cfg(target_os = "windows")]
    crate::disable_browser_keys(&window);
    window.show()?;
    crate::focus(&window);
    Ok(())
}

/// Puts the title in `language`, for a window that is open when 表示言語 changes.
pub fn follow_language(app: &AppHandle, language: Language) {
    if let Some(window) = app.get_webview_window(SETTINGS_WINDOW)
        && let Err(err) = window.set_title(language.settings_title())
    {
        eprintln!("could not put the settings window's title in the display language: {err}");
    }
}

/// Hides the settings window along with the main window, as 常駐 does (doc-1 §5.1).
pub fn hide_with_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS_WINDOW)
        && let Err(err) = window.hide()
    {
        eprintln!("could not hide the settings window: {err}");
    }
}

/// Shows the settings window again when the main window comes back from 常駐, if it was open then.
/// Called before the main window is shown, so the main window ends up in front.
pub fn show_with_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS_WINDOW)
        && !window.is_visible().unwrap_or(true)
        && let Err(err) = window.show()
    {
        eprintln!("could not show the settings window again: {err}");
    }
}

/// Destroys the settings window with the main window, whose closing ends the app when 常駐 is off:
/// the draft goes without the question, as it went with the settings modal. Without this the
/// settings window would keep the app running with no main window.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::Destroyed = event else {
        return;
    };
    let app = window.app_handle();
    if window.label() == MAIN_WINDOW {
        if let Some(settings) = app.get_webview_window(SETTINGS_WINDOW)
            && let Err(err) = settings.destroy()
        {
            eprintln!("could not close the settings window: {err}");
        }
    } else if window.label() == SETTINGS_WINDOW {
        let _ = app.emit_to(MAIN_WINDOW, SETTINGS_CLOSED_EVENT, ());
    }
}
