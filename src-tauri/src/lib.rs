pub mod commands;
pub mod locale;
pub mod qr;
pub mod shortcut;
pub mod tray;
pub mod window;
use image::GrayImage;
use std::sync::Mutex;
pub struct SessionState(pub Mutex<Option<qr::GrayVariants>>);

// 装配总线
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {
            println!("已有实例在运行");
        }))
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .manage(SessionState(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![
            // 前端可调用的所有命令都在这里注册
            commands::capture_screen,
            commands::show_scan_window,
            commands::hide_scan_window,
            commands::scan_region_from_screen,
            commands::clear_session_cache,
            commands::show_window,
            commands::update_global_shortcut,
            commands::temp_unregister_hotkey,
            commands::restore_hotkey,
            qr::scan_qr_from_image_data, // 新增的 Rust 二维码识别
        ])
        .setup(|app| {
            tray::setup_tray(app)?; // 托盘
            shortcut::setup_shortcut(app)?; // 快捷键
            tray::notify_started(app); // 启动通知
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("应用启动失败");
}
