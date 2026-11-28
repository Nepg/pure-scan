use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_store::StoreExt;

use crate::commands::show_scan_window;

pub fn update_global_shortcut(
    app: tauri::AppHandle,
    old_shortcut: Option<String>,
    new_shortcut: String,
) -> Result<(), String> {
    if old_shortcut.as_ref() == Some(&new_shortcut) {
        return Ok(());
    }
    let manager = app.global_shortcut();
    if let Some(old) = old_shortcut {
        if let Ok(parsed_old) = old.parse::<Shortcut>() {
            let _ = manager.unregister(parsed_old);
        }
    }
    let new_sc: Shortcut = new_shortcut
        .parse()
        .map_err(|e| format!("无效的快捷键格式: {}", e))?;
    let _ = manager.unregister(new_sc);
    manager
        .on_shortcut(new_sc, move |app_handle, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let _ = show_scan_window(app_handle.clone());
            }
        })
        .map_err(|e| format!("注册快捷键失败: {}", e))?;
    Ok(())
}

pub fn setup_shortcut(app: &tauri::App) -> tauri::Result<()> {
    let app_handle = app.handle();
    let hotkey_str = if let Ok(store) = app_handle.store("settings.json") {
        store
            .get("global_shortcut")
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| "Alt+S".to_string())
    } else {
        "Alt+S".to_string()
    };
    let _ = update_global_shortcut(app_handle.clone(), None, hotkey_str);
    Ok(())
}

pub fn temp_unregister_hotkey(app: tauri::AppHandle, hotkey: String) {
    let manager = app.global_shortcut();
    if let Ok(sc) = hotkey.parse::<Shortcut>() {
        let _ = manager.unregister(sc);
    }
}

pub fn restore_hotkey(app: tauri::AppHandle, hotkey: String) -> Result<(), String> {
    let sc = hotkey.parse::<Shortcut>().map_err(|e| e.to_string())?;
    let manager = app.global_shortcut();
    let _ = manager.unregister(sc);
    manager
        .on_shortcut(sc, move |app_handle, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let _ = show_scan_window(app_handle.clone());
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}
