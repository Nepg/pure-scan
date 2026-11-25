#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::Cursor;

use serde::Deserialize;
use std::sync::OnceLock;

use base64::{Engine as _, engine::general_purpose};
use image::ImageFormat;
use xcap::Monitor;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager};

use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_store::StoreExt;

// ==================== 命令 ====================
#[derive(Debug, Deserialize)]
struct RustLocale {
    pub tray_scan: String,
    pub tray_settings: String,
    pub tray_quit: String,
    pub notify_start_title: String,
    pub notify_start_body: String,
}

#[cfg(feature = "lang-zh")]
static RAW_LOCALE: &str = include_str!("./locales/zh-CN.json");

#[cfg(feature = "lang-en")]
static RAW_LOCALE: &str = include_str!("./locales/en.json");

static RUST_LOCALE: OnceLock<RustLocale> = OnceLock::new();

fn get_locale() -> &'static RustLocale {
    RUST_LOCALE.get_or_init(|| {
        serde_json::from_str(RAW_LOCALE)
            .expect("Rust locale json parse failed, check json file syntax")
    })
}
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
        // 先记下当前状态，必须在 show 之前读
        let already_visible = window.is_visible().unwrap_or(false);

        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;

        // 只有从"没开"变"开"时才通知前端重新截图
        if !already_visible {
            window.emit("scan:open", ()).map_err(|e| e.to_string())?;
        }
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

// ==================== 快捷键管理 ====================

/// 前端调用的动态更新快捷键命令
#[tauri::command]
fn update_global_shortcut(
    app: tauri::AppHandle,
    old_shortcut: Option<String>,
    new_shortcut: String,
) -> Result<(), String> {
    // ✅新增：新旧完全一样，直接返回，不做任何操作
    if old_shortcut.as_ref() == Some(&new_shortcut) {
        return Ok(());
    }

    let manager = app.global_shortcut();
    // 1. 尝试注销旧热键
    if let Some(old) = old_shortcut {
        if let Ok(parsed_old) = old.parse::<Shortcut>() {
            let _ = manager.unregister(parsed_old);
        }
    }
    // 2. 解析新的字符串
    let new_sc: Shortcut = new_shortcut
        .parse()
        .map_err(|e| format!("无效的快捷键格式: {}", e))?;
    // 注销新热键，清理残留回调
    let _ = manager.unregister(new_sc);
    // 注册新热键
    manager
        .on_shortcut(new_sc, move |app_handle, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let _ = show_scan_window(app_handle.clone());
            }
        })
        .map_err(|e| format!("注册快捷键失败: {}", e))?;
    Ok(())
}

/// 启动时加载快捷键
fn setup_shortcut(app: &tauri::App) -> tauri::Result<()> {
    let app_handle = app.handle();

    // 尝试从 store 读取，如果读取失败或没有，则用默认的 Alt+S
    let hotkey_str = if let Ok(store) = app_handle.store("settings.json") {
        store
            .get("global_shortcut")
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| "Alt+S".to_string())
    } else {
        "Alt+S".to_string()
    };

    // 调用上面的更新逻辑进行初始化注册
    let _ = update_global_shortcut(app_handle.clone(), None, hotkey_str);

    Ok(())
}

#[tauri::command]
fn temp_unregister_hotkey(app: tauri::AppHandle, hotkey: String) {
    let manager = app.global_shortcut();
    if let Ok(sc) = hotkey.parse::<Shortcut>() {
        let _ = manager.unregister(sc);
    }
}

#[tauri::command]
fn restore_hotkey(app: tauri::AppHandle, hotkey: String) -> Result<(), String> {
    let sc = hotkey.parse::<Shortcut>().map_err(|e| e.to_string())?;
    let manager = app.global_shortcut();
    let _ = manager.unregister(sc);

    manager
        .on_shortcut(sc, move |app_handle, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let _ = show_scan_window(app_handle.clone());
            }
        })
        .map_err(|e| e.to_string())?; // ✅手动转成String，再?
    Ok(())
}

// ==================== 设置窗口 ====================

fn open_setting(app: &tauri::AppHandle, _tab: &str) {
    if let Some(w) = app.get_webview_window("setting") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }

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
            let _ = w.show();
            let _ = w.set_focus();
        }
        Err(e) => {
            eprintln!("创建设置窗口失败: {e}");
        }
    }
}

// ==================== 托盘 / 通知 ====================

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let loc = get_locale();
    // ↓↓↓ 这里把硬编码字符串替换成loc里面的字段
    let scan_item = MenuItem::with_id(app, "scan", &loc.tray_scan, true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", &loc.tray_settings, true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", &loc.tray_quit, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&scan_item, &settings_item, &quit_item])?;

    TrayIconBuilder::new()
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

fn notify_started(app: &tauri::App) {
    let loc = get_locale();
    let _ = app
        .notification()
        .builder()
        .title(&loc.notify_start_title)
        .body(&loc.notify_start_body)
        .show();
}

// ==================== 入口 ====================

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {
            println!("已有实例在运行");
        }))
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            capture_screen,
            show_scan_window,
            hide_scan_window,
            show_window,
            update_global_shortcut,
            temp_unregister_hotkey,
            restore_hotkey
        ])
        .setup(|app| {
            setup_tray(app)?;
            setup_shortcut(app)?; // 这里会调用新的 setup_shortcut
            notify_started(app);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("应用启动失败");
}
