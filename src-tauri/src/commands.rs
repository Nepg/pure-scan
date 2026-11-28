use base64::Engine as _;
use image::codecs::jpeg::JpegEncoder;
use tauri::{Emitter, Manager};

use crate::shortcut;

#[tauri::command]
pub fn capture_screen(app: tauri::AppHandle) -> Result<String, String> {
    let monitors = xcap::Monitor::all().map_err(|e| e.to_string())?;
    if monitors.is_empty() {
        return Err("未检测到显示器".to_string());
    }

    let mut target_monitor = monitors[0].clone();
    if let Some(window) = app.get_webview_window("scan") {
        if let Ok(cursor) = window.cursor_position() {
            if let Ok(m) = xcap::Monitor::from_point(cursor.x as i32, cursor.y as i32) {
                target_monitor = m;
            }
        }
    }

    let image = target_monitor.capture_image().map_err(|e| e.to_string())?;
    let rgb = image::DynamicImage::ImageRgba8(image).to_rgb8();
    let mut buffer = Vec::new();
    let encoder = JpegEncoder::new_with_quality(std::io::Cursor::new(&mut buffer), 80);
    image::DynamicImage::ImageRgb8(rgb)
        .write_with_encoder(encoder)
        .map_err(|e| e.to_string())?;

    Ok(format!(
        "data:image/jpeg;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(&buffer)
    ))
}

#[tauri::command]
pub fn show_window(app: tauri::AppHandle, label: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn show_scan_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("scan") {
        let already_visible = window.is_visible().unwrap_or(false);
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
        if !already_visible {
            window.emit("scan:open", ()).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn hide_scan_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("scan") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn update_global_shortcut(
    app: tauri::AppHandle,
    old_shortcut: Option<String>,
    new_shortcut: String,
) -> Result<(), String> {
    shortcut::update_global_shortcut(app, old_shortcut, new_shortcut)
}

#[tauri::command]
pub fn temp_unregister_hotkey(app: tauri::AppHandle, hotkey: String) {
    shortcut::temp_unregister_hotkey(app, hotkey)
}

#[tauri::command]
pub fn restore_hotkey(app: tauri::AppHandle, hotkey: String) -> Result<(), String> {
    shortcut::restore_hotkey(app, hotkey)
}
