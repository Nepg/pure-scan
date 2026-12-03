use tauri::Manager;

pub fn open_setting(app: &tauri::AppHandle, _tab: &str) {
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
        // eprintln!("tauri.conf.json 中缺少 label 为 setting 的窗口配置");
        return;
    };
    match tauri::WebviewWindowBuilder::from_config(app, &cfg).and_then(|b| b.build()) {
        Ok(w) => {
            let _ = w.show();
            let _ = w.set_focus();
        }
        Err(e) => eprintln!("创建设置窗口失败: {e}"),
    }
}
