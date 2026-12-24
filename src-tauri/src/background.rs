//! 常駐 (doc-1 §5, TASK-40): with the setting on, closing the window hides it and releases the
//! engine instead of ending the app, so the app can be opened again — from the Dock on macOS, from
//! the notification area on Windows — without loading the screen again. On macOS the Dock's icon can
//! go too (TASK-44), leaving Finder, Spotlight and a double copy to open the app again.
//!
//! The window is hidden rather than destroyed (2026-12-08 owner decision): opening it again is then
//! immediate and keeps the source and the translation, at the cost of the WebView's processes
//! staying.

use std::sync::Arc;

use tauri::{AppHandle, Manager, Window, WindowEvent};

use crate::display_language::Language;
use crate::engine::Engine;
use crate::translate::Translator;
use crate::{MAIN_WINDOW, SettingsStore};

#[cfg(target_os = "windows")]
const TRAY: &str = "background";
#[cfg(target_os = "windows")]
const TRAY_OPEN: &str = "open";
#[cfg(target_os = "windows")]
const TRAY_QUIT: &str = "quit";

/// Hides the main window instead of closing it while 常駐 is on, stopping the translation in
/// progress and releasing the engine (2026-12-08 owner decision: at once, not after 自動解放までの時間).
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let app = window.app_handle();
    let settings = app.state::<Arc<SettingsStore>>().get();
    if window.label() != MAIN_WINDOW || !settings.run_in_background || !can_reopen(app) {
        return;
    }
    api.prevent_close();
    if let Err(err) = window.hide() {
        eprintln!("could not hide the window: {err}");
    }
    crate::settings_window::hide_with_main(app);
    if settings.hide_dock_icon {
        leave_dock(app);
    }
    app.state::<Translator>().stop();
    app.state::<Engine>().release();
}

/// Takes the app's icon out of the Dock while the window is hidden, on macOS (TASK-44). The app
/// becomes an accessory, as a menu bar app is, and is hidden so that macOS brings the app used
/// before it to the front: an accessory left active would keep the keyboard with no window to type
/// in. The policy is switched rather than `set_dock_visibility`, which tao ignores for a second
/// after the icon came back, so closing the window right after opening it would leave the icon.
#[cfg(target_os = "macos")]
fn leave_dock(app: &AppHandle) {
    if let Err(err) = app.set_activation_policy(tauri::ActivationPolicy::Accessory) {
        eprintln!("could not take the icon out of the Dock: {err}");
        return;
    }
    if let Err(err) = app.hide() {
        eprintln!("could not hand the front to another app: {err}");
    }
}

#[cfg(not(target_os = "macos"))]
fn leave_dock(app: &AppHandle) {
    let _ = app;
}

/// Puts the app's icon back in the Dock, and its menu bar back, before the window is shown again.
/// Harmless when the icon never left.
#[cfg(target_os = "macos")]
pub fn return_to_dock(app: &AppHandle) {
    if let Err(err) = app.set_activation_policy(tauri::ActivationPolicy::Regular) {
        eprintln!("could not put the icon back in the Dock: {err}");
    }
    if let Err(err) = app.show() {
        eprintln!("could not unhide the app: {err}");
    }
}

#[cfg(not(target_os = "macos"))]
pub fn return_to_dock(app: &AppHandle) {
    let _ = app;
}

/// Whether a hidden window could be brought back, and the app ended, by the user. On Windows only
/// the notification area icon offers both, so without it closing ends the app as before.
fn can_reopen(app: &AppHandle) -> bool {
    #[cfg(target_os = "windows")]
    {
        app.tray_by_id(TRAY).is_some()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = app;
        true
    }
}

/// Puts the notification area icon up while 常駐 is on and takes it down while it is off, on
/// Windows. macOS needs none: the Dock keeps the app's icon while it runs, and reopening from it
/// arrives as [`tauri::RunEvent::Reopen`].
pub fn show_tray(app: &AppHandle, shown: bool) {
    #[cfg(target_os = "windows")]
    {
        if !shown {
            app.remove_tray_by_id(TRAY);
        } else if app.tray_by_id(TRAY).is_none()
            && let Err(err) = build_tray(app)
        {
            eprintln!("could not put the icon in the notification area: {err}");
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (app, shown);
    }
}

/// Puts the notification area icon's menu in `language`, for one that is up when 表示言語 changes.
pub fn follow_language(app: &AppHandle, language: Language) {
    #[cfg(target_os = "windows")]
    if let Some(tray) = app.tray_by_id(TRAY)
        && let Err(err) = tray_menu(app, language).and_then(|menu| tray.set_menu(Some(menu)))
    {
        eprintln!("could not put the notification area menu in the display language: {err}");
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (app, language);
    }
}

#[cfg(target_os = "windows")]
fn tray_menu(app: &AppHandle, language: Language) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};

    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, TRAY_OPEN, language.tray_open(), true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, TRAY_QUIT, language.tray_quit(), true, None::<&str>)?,
        ],
    )
}

#[cfg(target_os = "windows")]
fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let language = app
        .state::<Arc<SettingsStore>>()
        .get()
        .display_language
        .language();
    let menu = tray_menu(app, language)?;
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip(&app.package_info().name)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            TRAY_OPEN => crate::launched_again(app),
            TRAY_QUIT => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::launched_again(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
