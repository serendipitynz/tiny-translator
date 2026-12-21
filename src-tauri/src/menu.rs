//! The macOS menu bar: Tauri's default menu, with Quit moved from Cmd+Q to Option+Cmd+Q (doc-1
//! §5.1, TASK-46) and Settings… on Cmd+, (doc-1 §8.5, TASK-45). Cmd+Q is left to no menu item, so it reaches the screen, which closes the window as
//! Cmd+W does. The Dock menu's Quit arrives as an Apple event rather than through this menu, so it
//! still ends the app at once.
//!
//! Not Cmd+Shift+Q, which the task first asked for: macOS keeps it for Log Out and drops it from an
//! app's menu item, so the item would show no shortcut and the keys would be left to Log Out.
//!
//! Built here item by item rather than by editing `Menu::default`: finding its Quit by position or
//! by label would break silently when Tauri changes its default.

use tauri::menu::{
    AboutMetadata, HELP_SUBMENU_ID, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
    WINDOW_SUBMENU_ID,
};
use tauri::{AppHandle, Emitter, Runtime};

const QUIT: &str = "quit";
const SETTINGS: &str = "settings";

/// Asks the screen to open the settings screen, the one already open counting as opened.
const OPEN_SETTINGS_EVENT: &str = "open-settings";

pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let package = app.package_info();
    let config = app.config();
    let about = AboutMetadata {
        name: Some(package.name.clone()),
        version: Some(package.version.to_string()),
        copyright: config.bundle.copyright.clone(),
        authors: config
            .bundle
            .publisher
            .clone()
            .map(|publisher| vec![publisher]),
        ..Default::default()
    };
    // `app.exit` rather than the predefined Quit, whose `terminate:` is bound to Cmd+Q. Named as the
    // predefined one names itself, like the rest of this English menu.
    let quit = MenuItem::with_id(
        app,
        QUIT,
        format!("Quit {}", package.name),
        true,
        Some("Option+Cmd+Q"),
    )?;
    // In English like the rest of the menu (2026-12-21 owner decision), as macOS's own apps name it.
    let settings = MenuItem::with_id(app, SETTINGS, "Settings…", true, Some("Cmd+,"))?;
    Menu::with_items(
        app,
        &[
            &Submenu::with_items(
                app,
                package.name.clone(),
                true,
                &[
                    &PredefinedMenuItem::about(app, None, Some(about))?,
                    &PredefinedMenuItem::separator(app)?,
                    &settings,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::services(app, None)?,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::hide(app, None)?,
                    &PredefinedMenuItem::hide_others(app, None)?,
                    &PredefinedMenuItem::separator(app)?,
                    &quit,
                ],
            )?,
            &Submenu::with_items(
                app,
                "File",
                true,
                &[&PredefinedMenuItem::close_window(app, None)?],
            )?,
            &Submenu::with_items(
                app,
                "Edit",
                true,
                &[
                    &PredefinedMenuItem::undo(app, None)?,
                    &PredefinedMenuItem::redo(app, None)?,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::cut(app, None)?,
                    &PredefinedMenuItem::copy(app, None)?,
                    &PredefinedMenuItem::paste(app, None)?,
                    &PredefinedMenuItem::select_all(app, None)?,
                ],
            )?,
            &Submenu::with_items(
                app,
                "View",
                true,
                &[&PredefinedMenuItem::fullscreen(app, None)?],
            )?,
            // The ids make AppKit treat these two as its Window and Help menus, as with the default.
            &Submenu::with_id_and_items(
                app,
                WINDOW_SUBMENU_ID,
                "Window",
                true,
                &[
                    &PredefinedMenuItem::minimize(app, None)?,
                    &PredefinedMenuItem::maximize(app, None)?,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::close_window(app, None)?,
                ],
            )?,
            &Submenu::with_id_and_items(app, HELP_SUBMENU_ID, "Help", true, &[])?,
        ],
    )
}

/// Quit ends the app whatever 常駐 is set to; `RunEvent::Exit` then ends the engine (doc-1 §5).
/// Settings… brings the window up first, as reopening does: the menu stays in reach while 常駐 hides
/// the window with the Dock's icon kept.
pub fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    if event.id() == QUIT {
        app.exit(0);
    } else if event.id() == SETTINGS {
        crate::bring_up(app);
        let _ = app.emit(OPEN_SETTINGS_EVENT, ());
    }
}
