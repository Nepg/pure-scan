#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Deserialize;
use std::sync::OnceLock;

use base64::Engine as _;
use image::codecs::jpeg::JpegEncoder;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager};

use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_store::StoreExt;

// ==================== 命令 ====================
// ==================== 编译期国际化 Locale ====================
/// Rust侧原生UI文案：托盘菜单、程序启动通知
/// ⚠️注意：由Cargo feature(lang‑zh / lang‑en)编译期嵌入，运行时不可切换语言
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

/// 全局缓存解析后的locale对象，程序生命周期仅解析一次JSON
static RUST_LOCALE: OnceLock<RustLocale> = OnceLock::new();

/// 获取当前编译版本的本地化文案
fn get_locale() -> &'static RustLocale {
    RUST_LOCALE.get_or_init(|| {
        serde_json::from_str(RAW_LOCALE)
            .expect("Rust locale json parse failed, check json file syntax")
    })
}

/// 截取主屏幕，返回 base64 格式图片
/// 截取当前鼠标所在屏幕，返回 JPEG 格式（体积小，解码快）
#[tauri::command]
fn capture_screen(app: tauri::AppHandle) -> Result<String, String> {
    let monitors = xcap::Monitor::all().map_err(|e| e.to_string())?;
    if monitors.is_empty() {
        return Err("未检测到显示器".to_string());
    }

    // 【新版优点】尝试通过光标位置找到对应显示器
    let mut target_monitor = monitors[0].clone();
    if let Some(window) = app.get_webview_window("scan") {
        if let Ok(cursor) = window.cursor_position() {
            if let Ok(m) = xcap::Monitor::from_point(cursor.x as i32, cursor.y as i32) {
                target_monitor = m;
            }
        }
    }

    let image = target_monitor.capture_image().map_err(|e| e.to_string())?;

    // 【新版优点】JPEG 编码质量 80，防止高分辨率下 Base64 字符串过大卡死前端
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
        // 仅窗口从【未显示→显示】才发送事件通知前端重新截图；避免重复截图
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

/// 前端调用：动态更新全局扫码热键；自动注销旧快捷键、注册新快捷键
#[tauri::command]
fn update_global_shortcut(
    app: tauri::AppHandle,
    old_shortcut: Option<String>,
    new_shortcut: String,
) -> Result<(), String> {
    // 新旧快捷键完全一致，直接返回，跳过重复注册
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

/// 应用启动初始化快捷键：读取settings.json配置，无配置回退默认 Alt+S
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

/// 打开设置窗口；窗口不存在则根据tauri.conf.json配置动态创建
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

/// 初始化系统托盘图标 + 右键菜单，绑定菜单点击事件
/// 菜单文本取自 get_locale()，跟随编译feature语言
fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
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
                    // 托盘左键唤起扫码窗口
                    let _ = show_scan_window(tray.app_handle().clone());
                }
            }
        })
        .build(app)?;

    // 注意：on_menu_event闭包第一个参数已经是 &AppHandle，不要再调用 .handle()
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

/// APP启动完成弹出系统原生通知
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
            setup_tray(app)?; // 初始化系统托盘
            setup_shortcut(app)?; // 加载并注册全局热键
            notify_started(app); // 弹出启动通知
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("应用启动失败");
}
