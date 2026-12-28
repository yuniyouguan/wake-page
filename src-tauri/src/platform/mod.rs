//! 操作系统相关能力，业务层只接收已确认就绪的本地网页地址。

#[cfg(windows)]
mod capture;
#[cfg(windows)]
pub use capture::render_cover;

#[cfg(not(windows))]
pub async fn render_cover(_: &tauri::AppHandle, _: String) -> Option<Vec<u8>> {
    None
}
#[cfg(windows)]
pub mod tray;

use crate::error::{OPEN_FAILED, Result};

/// 只打开实际服务生成的地址，调用方无法指定程序或脚本。
pub fn browser(url: &str) -> Result<()> {
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(|_| OPEN_FAILED)
}
