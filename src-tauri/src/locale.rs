use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
pub struct RustLocale {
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

pub fn get_locale() -> &'static RustLocale {
    RUST_LOCALE.get_or_init(|| {
        serde_json::from_str(RAW_LOCALE)
            .expect("Rust locale json parse failed, check json file syntax")
    })
}
