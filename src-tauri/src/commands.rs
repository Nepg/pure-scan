use crate::{SessionState, qr, shortcut};
use serde::Serialize;
use tauri::{Emitter, Manager, State};

#[derive(Serialize)]
pub struct ScreenInfo {
    pub width: u32,
    pub height: u32,
}

// 接收原图和坐标，直接在 Rust 裁剪并识别
// commands.rs
#[tauri::command]
pub fn scan_region_from_screen(
    state: State<'_, SessionState>,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<Vec<qr::ScanResult>, String> {
    let lock = state.0.lock().unwrap();
    let img = lock.as_ref().ok_or_else(|| "缓存为空".to_string())?;
    let img_w = img.width();
    let img_h = img.height();
    if x >= img_w || y >= img_h {
        return Err("坐标超出图像范围".to_string());
    }
    let crop_w = width.min(img_w - x);
    let crop_h = height.min(img_h - y);
    let cropped = img.crop_imm(x, y, crop_w, crop_h);
    let rgba_bytes = cropped.to_rgba8().into_raw();
    qr::scan_qr_from_image_data(rgba_bytes, crop_w, crop_h)
}

#[tauri::command]
pub fn clear_session_cache(state: State<'_, SessionState>) {
    *state.0.lock().unwrap() = None;
}

#[tauri::command]
pub fn capture_screen(
    app: tauri::AppHandle,
    state: State<'_, SessionState>,
) -> Result<ScreenInfo, String> {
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
    let dynamic_image = image::DynamicImage::ImageRgba8(image);

    let width = dynamic_image.width();
    let height = dynamic_image.height();

    // 原图存入缓存
    *state.0.lock().unwrap() = Some(dynamic_image);

    Ok(ScreenInfo { width, height })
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
pub fn hide_scan_window(
    app: tauri::AppHandle,
    state: State<'_, SessionState>,
) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("scan") {
        window.hide().map_err(|e| e.to_string())?;
    }
    // 隐藏窗口同时兜底清空截图缓存
    *state.0.lock().unwrap() = None;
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
