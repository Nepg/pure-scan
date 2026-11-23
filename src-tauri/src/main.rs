#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::{Engine as _, engine::general_purpose};
use image::ImageFormat;
use std::io::Cursor;
use tauri::Emitter;
use tauri::Manager;

// 托盘核心 API + 鼠标按钮枚举（正确路径在 tray 模块内）
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};

// 全局快捷键：补充类型
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutEvent, ShortcutState};

// 系统通知
use tauri_plugin_notification::NotificationExt;

use xcap::Monitor;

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

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            capture_screen,
            show_scan_window,
            hide_scan_window
        ])
        .setup(|app| {
            // 1. 构建托盘右键菜单
            let settings_item = MenuItem::with_id(app, "settings", "设置", true, None::<&str>)?;
            let about_item = MenuItem::with_id(app, "about", "关于", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&settings_item, &about_item, &quit_item])?;

            // 2. 创建系统托盘（核心内置 API）
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    // 左键托盘：启动扫码
                    if let TrayIconEvent::Click { button, .. } = event {
                        if button == MouseButton::Left {
                            let app = tray.app_handle();
                            let _ = show_scan_window(app.clone());
                        }
                    }
                })
                .build(app)?;

            // 3. 监听托盘菜单点击事件
            // 3. 监听托盘菜单点击事件
            app.on_menu_event(|app, event| {
                match event.id().as_ref() {
                    "settings" => {
                        // 打开独立设置窗口
                        if let Some(win) = app.get_webview_window("setting") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        } else {
                            // 不存在则创建
                            let _ = tauri::WebviewWindowBuilder::from_config(
                                app,
                                &app.config().app.windows[1],
                            )
                            .unwrap()
                            .build()
                            .unwrap();
                        }
                    }
                    "about" => {
                        if let Some(win) = app.get_webview_window("setting") {
                            let _ = win.show();
                            let _ = win.set_focus();
                            let _ = win.emit("about:open", ());
                        } else {
                            let win = tauri::WebviewWindowBuilder::from_config(
                                app,
                                &app.config().app.windows[1],
                            )
                            .unwrap()
                            .build()
                            .unwrap();
                            let _ = win.emit("about:open", ());
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                }
            });

            // 4. 原有快捷键、启动通知代码保持不动
            // 4. 快捷键（on_shortcut 已包含注册，删掉单独的 register，避免 HotKey 重复注册 panic）
            app.global_shortcut()
                .on_shortcut("Alt+S", |app, _shortcut, event: ShortcutEvent| {
                    if event.state == ShortcutState::Pressed {
                        let _ = show_scan_window(app.clone());
                    }
                })
                .unwrap();

            app.notification()
                .builder()
                .title("Pure Scan 已启动")
                .body("按 Alt+S 开始扫码，右键托盘图标查看菜单。")
                .show()
                .unwrap();

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("应用启动失败");
}
