//! 为桌面和 MCP 提供一致的静态项目检测入口。

mod inspect;
mod manifest;
mod model;
mod path;

use crate::error::Issue;
pub use path::resource;

#[cfg(test)]
pub use model::ENTRY;
pub use model::{Project, Scope, UNREADABLE};
use std::path::PathBuf;

/// 清单和检测结果使用同一个静态托管标识。
const STATIC_DRIVER: &str = "static";

/// 将磁盘操作移交给阻塞线程，保持界面与本机 HTTP 服务可响应。
pub async fn inspect(path: PathBuf, entry: Option<String>) -> Result<Project, Issue> {
    tokio::task::spawn_blocking(move || inspect::from_path(&path, entry.as_deref()))
        .await
        .map_err(|_| UNREADABLE)?
}
