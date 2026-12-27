use eframe::egui::{Context, ViewportCommand};
use serde::{Deserialize, Serialize};
use std::sync::{
    LazyLock,
    atomic::{AtomicBool, Ordering},
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    System,
    Chinese,
    English,
}

#[cfg(windows)]
fn system_english() -> bool {
    // LANGID's low ten bits are the primary language. 0x04 covers Chinese locales.
    (unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3ff) != 4
}
#[cfg(not(windows))]
fn system_english() -> bool {
    #[cfg(target_os = "macos")]
    if let Ok(out) = std::process::Command::new("/usr/bin/defaults")
        .args(["read", "-g", "AppleLanguages"])
        .output()
    {
        if out.status.success() {
            if let Some(first) = String::from_utf8_lossy(&out.stdout).split('"').nth(1) {
                return !first.starts_with("zh");
            }
        }
    }
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|s| !s.is_empty())
        .is_none_or(|s| !s.starts_with("zh"))
}
static SYSTEM_EN: LazyLock<bool> = LazyLock::new(system_english);
static ENGLISH: AtomicBool = AtomicBool::new(false);

impl Language {
    pub fn activate(self, ctx: &Context) {
        let en = match self {
            Self::System => *SYSTEM_EN,
            Self::Chinese => false,
            Self::English => true,
        };
        ENGLISH.store(en, Ordering::Relaxed);
        let title = if cfg!(feature = "preview") {
            tr("映廊  ·  本地预览", "LumaWall Preview")
        } else {
            tr("映廊  ·  LumaWall", "LumaWall")
        };
        ctx.send_viewport_cmd(ViewportCommand::Title(format!(
            "{title}  {}",
            env!("CARGO_PKG_VERSION")
        )));
        ctx.request_repaint();
    }
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}
pub fn tr<'a>(zh: &'a str, en: &'a str) -> &'a str {
    if english() { en } else { zh }
}
// Both languages are checked by Rust's format! macro, including captured arguments.
macro_rules! fmt_tr {
    ($zh:literal, $en:literal $(, $arg:expr)* $(,)?) => {{
        if crate::i18n::english(){format!($en $(,$arg)*)}else{format!($zh $(,$arg)*)}
    }}
}
