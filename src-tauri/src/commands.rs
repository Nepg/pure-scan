use base64::Engine as _;
use image::codecs::jpeg::JpegEncoder;
use tauri::{Emitter, Manager};

use crate::{qr, shortcut}; // 引入 qr 模块

// 接收原图和坐标，直接在 Rust 裁剪并识别
#[tauri::command]
pub fn scan_region_from_screen(
    image_base64: String,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<qr::ScanResult, String> {
    // 1. 解析 Base64 为 Image
    let base64_str = image_base64.split(',').last().unwrap_or("");
    let img_bytes = base64::engine::general_purpose::STANDARD
        .decode(base64_str)
        .map_err(|e| format!("Base64 解码失败: {}", e))?;
    let img = image::load_from_memory(&img_bytes).map_err(|e| format!("图像加载失败: {}", e))?;

    // 2. 防止越界，安全裁剪
    let img_w = img.width();
    let img_h = img.height();
    if x >= img_w || y >= img_h {
        return Err("坐标超出图像范围".to_string());
    }
    let crop_w = width.min(img_w - x);
    let crop_h = height.min(img_h - y);
    println!(
        "原图尺寸: {}x{}, 裁剪坐标: ({},{}) 裁剪尺寸: {}x{}",
        img_w, img_h, x, y, crop_w, crop_h
    );
    let cropped = img.crop_imm(x, y, crop_w, crop_h);

    // 3. 转成 RGBA 字节数组
    let rgba_bytes = cropped.to_rgba8().into_raw();

    // 4. 交给 qr.rs 去识别
    qr::scan_qr_from_image_data(rgba_bytes, crop_w, crop_h)
}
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
    let encoder = JpegEncoder::new_with_quality(std::io::Cursor::new(&mut buffer), 90);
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
