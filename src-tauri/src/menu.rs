use std::collections::HashMap;

use tauri::menu::{MenuBuilder, MenuItemBuilder, MenuItemKind, PredefinedMenuItem, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager};

use crate::errors::CommandError;

/// Menu items that forward to the webview as window events. Everything else
/// (close window, quit, fullscreen) is handled natively below.
const MENU_EVENTS: &[(&str, &str)] = &[
    ("file_open_folder", "menu-open-folder"),
    ("file_import_files", "menu-import-files"),
    ("file_export", "menu-export"),
    ("view_toggle_sidebar", "menu-toggle-sidebar"),
    ("view_toggle_inspector", "menu-toggle-inspector"),
    ("view_lock_hidden", "menu-lock-hidden"),
    ("view_zoom_in", "menu-zoom-in"),
    ("view_zoom_out", "menu-zoom-out"),
    ("go_back", "menu-go-back"),
    ("go_forward", "menu-go-forward"),
    ("help_about", "menu-about"),
    ("help_check_updates", "menu-check-updates"),
    ("help_shortcuts", "menu-shortcuts"),
    ("file_settings", "menu-settings"),
];

/// Photo menu items share one window event; the rest of the id names the action.
const PHOTO_PREFIX: &str = "photo_";

/// Help items that open a page in the browser. Handled natively, so they work
/// even when the page is busy or broken.
const HELP_LINKS: &[(&str, &str)] = &[
    (
        "help_ask_question",
        "https://github.com/Davin-X/visto-gallery/discussions",
    ),
    (
        "help_report_problem",
        "https://github.com/Davin-X/visto-gallery/issues/new?template=bug_report.md",
    ),
];

/// The web page a Help menu item opens, when there is one.
pub fn help_link_for_id(id: &str) -> Option<&'static str> {
    HELP_LINKS
        .iter()
        .find(|(item_id, _)| *item_id == id)
        .map(|(_, url)| *url)
}

/// The window event a menu item id maps to, when there is one.
pub fn menu_event_for_id(id: &str) -> Option<&'static str> {
    MENU_EVENTS
        .iter()
        .find(|(item_id, _)| *item_id == id)
        .map(|(_, window_event)| *window_event)
}

/// Emit the window event for `id` on the main window. Returns true when the
/// id was a forwarding menu item.
pub fn dispatch_menu_event(app: &AppHandle, id: &str) -> bool {
    let (window_event, action) = match id.strip_prefix(PHOTO_PREFIX) {
        Some(action) => ("menu-photo", action.to_string()),
        None => match menu_event_for_id(id) {
            Some(window_event) => (window_event, String::new()),
            None => return false,
        },
    };
    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(window) = app_handle.get_webview_window("main") {
            let _ = window.emit(window_event, action);
        }
    });
    true
}

/// Turn menu items on or off by id, so the bar only offers what the current
/// screen can do. Ids that are not in the menu are ignored.
#[tauri::command]
pub fn set_menu_enabled(app: AppHandle, items: HashMap<String, bool>) -> Result<(), CommandError> {
    let failed = |error: tauri::Error| CommandError::internal(error.to_string());
    let Some(menu) = app.menu() else {
        return Ok(());
    };
    for entry in menu.items().map_err(failed)? {
        let MenuItemKind::Submenu(submenu) = entry else {
            continue;
        };
        for (id, enabled) in &items {
            match submenu.get(id.as_str()) {
                Some(MenuItemKind::MenuItem(item)) => item.set_enabled(*enabled),
                Some(MenuItemKind::Submenu(item)) => item.set_enabled(*enabled),
                _ => Ok(()),
            }
            .map_err(failed)?;
        }
    }
    Ok(())
}

pub fn create_menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    // App menu. macOS names the first submenu after the app whatever its title,
    // so File has to come second to show up as File.
    let about = MenuItemBuilder::new("About VistoGallery")
        .id("help_about")
        .build(app)?;

    let check_updates = MenuItemBuilder::new("Check for Updates…")
        .id("help_check_updates")
        .build(app)?;

    let settings = MenuItemBuilder::new("Settings…")
        .id("file_settings")
        .accelerator("CmdOrCtrl+,")
        .build(app)?;

    let quit = MenuItemBuilder::new("Quit VistoGallery")
        .id("file_quit")
        .accelerator("CmdOrCtrl+Q")
        .build(app)?;

    #[cfg(not(target_os = "windows"))]
    let app_menu = SubmenuBuilder::new(app, "VistoGallery")
        .items(&[
            &about,
            &check_updates,
            &PredefinedMenuItem::separator(app)?,
            &settings,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ])
        .build()?;

    #[cfg(target_os = "windows")]
    let app_menu = SubmenuBuilder::new(app, "VistoGallery")
        .items(&[
            &about,
            &check_updates,
            &PredefinedMenuItem::separator(app)?,
            &settings,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ])
        .build()?;

    // File menu
    let open_folder = MenuItemBuilder::new("Open Folder…")
        .id("file_open_folder")
        .accelerator("CmdOrCtrl+O")
        .build(app)?;

    let import_files = MenuItemBuilder::new("Import Files…")
        .id("file_import_files")
        .accelerator("CmdOrCtrl+I")
        .build(app)?;

    let export = MenuItemBuilder::new("Export…")
        .id("file_export")
        .accelerator("CmdOrCtrl+E")
        .build(app)?;

    let close_window = MenuItemBuilder::new("Close Window")
        .id("file_close_window")
        .accelerator("CmdOrCtrl+W")
        .build(app)?;

    let file_menu = SubmenuBuilder::new(app, "File")
        .items(&[
            &open_folder,
            &import_files,
            &PredefinedMenuItem::separator(app)?,
            &export,
            &PredefinedMenuItem::separator(app)?,
            &close_window,
        ])
        .build()?;

    // Edit menu
    let cut = PredefinedMenuItem::cut(app, Some("Cut"))?;
    let copy = PredefinedMenuItem::copy(app, Some("Copy"))?;
    let paste = PredefinedMenuItem::paste(app, Some("Paste"))?;
    let select_all = PredefinedMenuItem::select_all(app, Some("Select All"))?;

    #[cfg(not(target_os = "windows"))]
    let edit_menu = {
        let undo = PredefinedMenuItem::undo(app, Some("Undo"))?;
        let redo = PredefinedMenuItem::redo(app, Some("Redo"))?;
        SubmenuBuilder::new(app, "Edit")
            .items(&[
                &undo,
                &redo,
                &PredefinedMenuItem::separator(app)?,
                &cut,
                &copy,
                &paste,
                &PredefinedMenuItem::separator(app)?,
                &select_all,
            ])
            .build()?
    };

    #[cfg(target_os = "windows")]
    let edit_menu = SubmenuBuilder::new(app, "Edit")
        .items(&[&cut, &copy, &paste, &select_all])
        .build()?;

    // macOS uses muda's native fullscreen toggle; Windows handles it on the app window.
    let toggle_sidebar = MenuItemBuilder::new("Toggle Sidebar")
        .id("view_toggle_sidebar")
        .accelerator("CmdOrCtrl+\\")
        .build(app)?;

    let toggle_inspector = MenuItemBuilder::new("Toggle Inspector")
        .id("view_toggle_inspector")
        .accelerator("CmdOrCtrl+Alt+I")
        .build(app)?;

    #[cfg(target_os = "windows")]
    let lock_hidden_accelerator = "Ctrl+L";
    #[cfg(not(target_os = "windows"))]
    let lock_hidden_accelerator = "Ctrl+Cmd+L";

    let lock_hidden = MenuItemBuilder::new("Lock Hidden")
        .id("view_lock_hidden")
        .accelerator(lock_hidden_accelerator)
        .build(app)?;

    let zoom_in = MenuItemBuilder::new("Zoom In")
        .id("view_zoom_in")
        .accelerator("CmdOrCtrl+=")
        .build(app)?;

    let zoom_out = MenuItemBuilder::new("Zoom Out")
        .id("view_zoom_out")
        .accelerator("CmdOrCtrl+-")
        .build(app)?;

    #[cfg(target_os = "windows")]
    let toggle_maximize = MenuItemBuilder::new("Maximize/Restore Window")
        .id("view_toggle_maximize")
        .build(app)?;

    #[cfg(not(target_os = "windows"))]
    let view_menu = SubmenuBuilder::new(app, "View")
        .items(&[
            &toggle_sidebar,
            &toggle_inspector,
            &PredefinedMenuItem::separator(app)?,
            &lock_hidden,
            &PredefinedMenuItem::separator(app)?,
            &zoom_in,
            &zoom_out,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::fullscreen(app, Some("Toggle Full Screen"))?,
        ])
        .build()?;

    #[cfg(target_os = "windows")]
    let view_menu = SubmenuBuilder::new(app, "View")
        .items(&[
            &toggle_sidebar,
            &toggle_inspector,
            &PredefinedMenuItem::separator(app)?,
            &lock_hidden,
            &PredefinedMenuItem::separator(app)?,
            &zoom_in,
            &zoom_out,
            &PredefinedMenuItem::separator(app)?,
            &toggle_maximize,
        ])
        .build()?;

    // Photo menu. The bare keys (F, R, 1) and Command-Delete stay out of the
    // accelerators: macOS would take them away from text fields.
    let photo_item = |id: &str, label: &str| {
        MenuItemBuilder::new(label)
            .id(format!("{PHOTO_PREFIX}{id}"))
            .build(app)
    };
    let mut rating = SubmenuBuilder::with_id(app, "photo_rating", "Rating");
    for (id, label) in [
        ("rate-0", "None"),
        ("rate-1", "1 Star"),
        ("rate-2", "2 Stars"),
        ("rate-3", "3 Stars"),
        ("rate-4", "4 Stars"),
        ("rate-5", "5 Stars"),
    ] {
        rating = rating.item(&photo_item(id, label)?);
    }

    let photo_menu = SubmenuBuilder::new(app, "Photo")
        .items(&[
            &photo_item("favorite", "Toggle Favorite")?,
            &rating.build()?,
            &PredefinedMenuItem::separator(app)?,
            &photo_item("rotate-left", "Rotate Left")?,
            &photo_item("rotate-right", "Rotate Right")?,
            &PredefinedMenuItem::separator(app)?,
            &photo_item("hidden", "Toggle Hidden")?,
            &photo_item(
                "trash",
                if cfg!(windows) {
                    "Move to Recycle Bin…"
                } else {
                    "Move to Trash…"
                },
            )?,
        ])
        .build()?;

    // Go menu
    let back = MenuItemBuilder::new("Back")
        .id("go_back")
        .accelerator("CmdOrCtrl+[")
        .build(app)?;

    let forward = MenuItemBuilder::new("Forward")
        .id("go_forward")
        .accelerator("CmdOrCtrl+]")
        .build(app)?;

    let go_menu = SubmenuBuilder::new(app, "Go")
        .items(&[&back, &forward])
        .build()?;

    // Window menu. The predefined item only maximizes on Windows, so Zoom goes
    // through the app's own maximize/restore handler there.
    let minimize = PredefinedMenuItem::minimize(app, None)?;
    #[cfg(windows)]
    let zoom = MenuItemBuilder::new("Zoom").id("window_zoom").build(app)?;
    #[cfg(not(windows))]
    let zoom = PredefinedMenuItem::maximize(app, Some("Zoom"))?;

    let window_menu = SubmenuBuilder::new(app, "Window")
        .items(&[&minimize, &zoom, &PredefinedMenuItem::separator(app)?])
        .build()?;

    // Help menu
    let shortcuts = MenuItemBuilder::new("Keyboard Shortcuts…")
        .id("help_shortcuts")
        .build(app)?;

    let ask_question = MenuItemBuilder::new("Ask a Question…")
        .id("help_ask_question")
        .build(app)?;

    let report_problem = MenuItemBuilder::new("Report a Problem…")
        .id("help_report_problem")
        .build(app)?;

    let help_menu = SubmenuBuilder::new(app, "Help")
        .items(&[
            &shortcuts,
            &PredefinedMenuItem::separator(app)?,
            &ask_question,
            &report_problem,
        ])
        .build()?;

    MenuBuilder::new(app)
        .items(&[
            &app_menu,
            &file_menu,
            &edit_menu,
            &view_menu,
            &photo_menu,
            &go_menu,
            &window_menu,
            &help_menu,
        ])
        .build()
}

#[cfg(test)]
mod tests {
    use super::{help_link_for_id, menu_event_for_id};

    #[test]
    fn forwarding_items_map_to_their_window_event() {
        assert_eq!(menu_event_for_id("file_export"), Some("menu-export"));
        assert_eq!(
            menu_event_for_id("help_check_updates"),
            Some("menu-check-updates")
        );
        assert_eq!(menu_event_for_id("help_shortcuts"), Some("menu-shortcuts"));
        assert_eq!(menu_event_for_id("file_settings"), Some("menu-settings"));
    }

    #[test]
    fn help_items_open_the_question_and_bug_pages() {
        assert!(help_link_for_id("help_ask_question").is_some_and(|u| u.ends_with("/discussions")));
        assert!(help_link_for_id("help_report_problem")
            .is_some_and(|u| u.ends_with("template=bug_report.md")));
        assert_eq!(help_link_for_id("help_shortcuts"), None);
    }

    #[test]
    fn native_items_and_unknown_ids_are_not_forwarded() {
        assert_eq!(menu_event_for_id("file_quit"), None);
        assert_eq!(menu_event_for_id("view_toggle_maximize"), None);
        assert_eq!(menu_event_for_id("window_zoom"), None);
        assert_eq!(menu_event_for_id("no_such_item"), None);
    }

    #[test]
    fn forwarding_ids_are_unique() {
        let mut ids: Vec<&'static str> = super::MENU_EVENTS.iter().map(|(id, _)| *id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), super::MENU_EVENTS.len());
    }
}
