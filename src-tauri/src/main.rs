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

// ==================== 首选项窗口 ====================

/// 打开首选项窗口并切到指定页签（general / about）
fn open_setting(app: &tauri::AppHandle, tab: &str) {
    // 已存在：直接显示 + 切页签
    if let Some(w) = app.get_webview_window("setting") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        let _ = app.emit_to("setting", "global:open_tab", tab.to_string());
        return;
    }

    // 不存在：按 tauri.conf.json 的配置新建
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

    // 不存在：按配置新建，但不要立刻显示
    if let Err(e) = tauri::WebviewWindowBuilder::from_config(app, &cfg).and_then(|b| b.build()) {
        eprintln!("创建设置窗口失败: {e}");
        return;
    }
    // 不再在这里调用 win.show()

    // 等待前端 mount 完并发送事件，前端会回调 show_window 来显示
    let app2 = app.clone();
    let tab2 = tab.to_string();
    std::thread::spawn(move || {
        // 可以稍微延长等待时间，确保前端监听器已就绪
        std::thread::sleep(std::time::Duration::from_millis(500));
        let _ = app2.emit_to("setting", "global:open_tab", tab2);
    });
}

// ==================== 托盘 / 快捷键 / 通知 ====================

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let settings_item = MenuItem::with_id(app, "settings", "首选项", true, None::<&str>)?;
    let about_item = MenuItem::with_id(app, "about", "关于", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&settings_item, &about_item, &quit_item])?;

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
        // 调试用，确认菜单 id 后可删
        println!("menu id = {:?}", event.id().as_ref());

        match event.id().as_ref() {
            "settings" => open_setting(app, "general"),
            "about" => open_setting(app, "about"),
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
        .title("Pure Scan 已启动")
        .body("按 Alt+S 开始扫码，右键托盘图标查看菜单。")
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
