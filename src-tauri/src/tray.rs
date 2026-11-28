use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri_plugin_notification::NotificationExt;

use crate::commands::show_scan_window;
use crate::locale::get_locale;
use crate::window::open_setting;

pub fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let loc = get_locale();
    let scan_item = MenuItem::with_id(app, "scan", &loc.tray_scan, true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", &loc.tray_settings, true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", &loc.tray_quit, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&scan_item, &settings_item, &quit_item])?;

    TrayIconBuilder::new()
        .tooltip("PureScan")
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button, .. } = event {
                if button == MouseButton::Left {
                    let _ = show_scan_window(tray.app_handle().clone());
                }
            }
        })
        .build(app)?;

    app.on_menu_event(|app, event| match event.id().as_ref() {
        "scan" => {
            let _ = show_scan_window(app.clone());
        }
        "settings" => open_setting(app, "general"),
        "quit" => app.exit(0),
        _ => {}
    });
    Ok(())
}

pub fn notify_started(app: &tauri::App) {
    let loc = get_locale();
    let _ = app
        .notification()
        .builder()
        .title(&loc.notify_start_title)
        .body(&loc.notify_start_body)
        .show();
}
