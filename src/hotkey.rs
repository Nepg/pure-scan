// src/hotkey.rs
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};
use slint::ComponentHandle;

pub struct HotkeyState {
    // 必须持有 manager，否则快捷键注册会失效
    pub _manager: GlobalHotKeyManager,
    pub current_hotkey: HotKey,
}

/// 初始化全局快捷键，并设置事件处理器
pub fn setup_hotkey<F>(on_trigger: F) -> Result<HotkeyState, String>
where
    F: Fn() + Send + Sync + 'static,
{
    let manager = GlobalHotKeyManager::new().map_err(|e| e.to_string())?;

    // 构造默认快捷键 Alt+S
    let hotkey = HotKey::new(Some(Modifiers::ALT), Code::KeyS);
    manager.register(hotkey).map_err(|e| e.to_string())?;

    // 使用 0.11.0 新增的 set_event_handler，注册全局回调
    // 这个处理器只会被调用一次，且必须在事件循环开始前设置
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            // 在回调中直接调用传入的闭包
            // 调用方（main.rs）负责在这个闭包内使用 invoke_from_event_loop 回到 Slint 主线程
            on_trigger();
        }
    }));

    Ok(HotkeyState {
        _manager: manager,
        current_hotkey: hotkey,
    })
}
