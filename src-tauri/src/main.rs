#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::Cursor;

use base64::{Engine as _, engine::general_purpose};
use image::ImageFormat;
use xcap::Monitor;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager};

use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutEvent, ShortcutState};
use tauri_plugin_notification::NotificationExt;

// ==================== 命令 ====================

/// 截取主屏幕，返回 base64 格式图片
#[tauri::command]
fn capture_screen() -> Result<String, String> {
    let monitors = Monitor::all().map_err(|e| e.to_string())?;
    let primary = monitors.first().ok_or("未检测到显示器")?;
    let image = primary.capture_image().map_err(|e| e.to_string())?;

    let mut buffer = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut buffer), ImageFormat::Png)
        .map_err(|e| e.to_string())?;

    let base64 = general_purpose::STANDARD.encode(&buffer);
    Ok(format!("data:image/png;base64,{}", base64))
}
/// 根据 label 显示窗口
#[tauri::command]
fn show_window(app: tauri::AppHandle, label: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}
/// 显示扫码窗口并触发重新截图
#[tauri::command]
fn show_scan_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("scan") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
        window.emit("scan:open", ()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// 隐藏扫码窗口
#[tauri::command]
fn hide_scan_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("scan") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ==================== 设置窗口 ====================
/// 打开设置窗口
fn open_setting(app: &tauri::AppHandle, _tab: &str) {
    // 窗口已经存在：直接显示+聚焦
    if let Some(w) = app.get_webview_window("setting") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }

    // 窗口不存在：直接创建并且show，不再后台藏着
    let Some(cfg) = app
        .config()
        .app
        .windows
        .iter()
        .find(|x| x.label == "setting")
        .cloned()
    else {
        eprintln!("tauri.conf.json 中缺少 label 为 setting 的窗口配置");
        return;
    };

    match tauri::WebviewWindowBuilder::from_config(app, &cfg).and_then(|b| b.build()) {
        Ok(w) => {
            // 创建完成立刻显示窗口
            let _ = w.show();
            let _ = w.set_focus();
        }
        Err(e) => {
            eprintln!("创建设置窗口失败: {e}");
        }
    }
}

// ==================== 托盘 / 快捷键 / 通知 ====================

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let settings_item = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    // 删掉 about_item，菜单只两个选项
    let menu = Menu::with_items(app, &[&settings_item, &quit_item])?;

    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            // 左键托盘：启动扫码
            if let TrayIconEvent::Click { button, .. } = event {
                if button == MouseButton::Left {
                    let _ = show_scan_window(tray.app_handle().clone());
                }
            }
        })
        .build(app)?;

    app.on_menu_event(|app, event| {
        println!("menu id = {:?}", event.id().as_ref());
        match event.id().as_ref() {
            "settings" => open_setting(app, "general"), // 固定打开通用页
            "quit" => app.exit(0),
            _ => {}
        }
    });
    Ok(())
}

fn setup_shortcut(app: &tauri::App) {
    // on_shortcut 内部已包含注册，不要再单独 register，否则重复注册会 panic
    app.global_shortcut()
        .on_shortcut("Alt+S", |app, _shortcut, event: ShortcutEvent| {
            if event.state == ShortcutState::Pressed {
                let _ = show_scan_window(app.clone());
            }
        })
        .expect("注册全局快捷键 Alt+S 失败");
}

fn notify_started(app: &tauri::App) {
    let _ = app
        .notification()
        .builder()
        .title("Pure Scan started")
        .body("Press Alt+S to start scanning, right‑click tray icon for menu.")
        .show();
}

// ==================== 入口 ====================

fn main() {
    tauri::Builder::default()
        // ---------- 插件 ----------
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {
            println!("已有实例在运行");
        }))
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        // ---------- 命令 ----------
        .invoke_handler(tauri::generate_handler![
            capture_screen,
            show_scan_window,
            hide_scan_window,
            show_window
        ])
        // ---------- 启动 ----------
        .setup(|app| {
            setup_tray(app)?;
            setup_shortcut(app);
            notify_started(app);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("应用启动失败");
}
