// src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hotkey;
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // 1. 创建所有 Slint 组件
    let scan_window = ScanWindow::new()?;
    let settings_window = SettingsWindow::new()?;
    let tray_icon = TrayIcon::new()?;

    scan_window.window().set_fullscreen(true);
    scan_window.hide()?;
    settings_window.hide()?;

    // 2. 获取弱引用，用于跨线程操作窗口
    let scan_weak = scan_window.as_weak();
    let settings_weak = settings_window.as_weak();

    // 3. 连接托盘菜单回调（与之前一致）
    tray_icon.on_request_scan({
        let scan_weak = scan_weak.clone();
        move || {
            if let Some(win) = scan_weak.upgrade() {
                let _ = win.show();
            }
        }
    });
    tray_icon.on_request_settings({
        let settings_weak = settings_weak.clone();
        move || {
            if let Some(win) = settings_weak.upgrade() {
                let _ = win.show();
            }
        }
    });
    tray_icon.on_request_quit(|| {
        let _ = slint::quit_event_loop();
    });

    // 4. 初始化全局快捷键，并传入切换窗口的逻辑
    let scan_weak_for_hotkey = scan_weak.clone();
    let _hotkey_state = hotkey::setup_hotkey(move || {
        // 该闭包在后台线程被调用，不能直接操作 Slint 组件
        // 必须通过 invoke_from_event_loop 回到主线程执行
        let scan_weak = scan_weak_for_hotkey.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = scan_weak.upgrade() {
                // 实现“唤起/切换”行为：可见则隐藏，不可见则显示
                if win.window().is_visible() {
                    let _ = win.hide();
                } else {
                    let _ = win.show();
                }
            }
        });
    })
    .expect("全局快捷键初始化失败，请检查是否被其他程序占用");

    println!("应用已启动。按 Alt+S 唤起扫码窗口。");
    slint::run_event_loop()?;

    Ok(())
}
