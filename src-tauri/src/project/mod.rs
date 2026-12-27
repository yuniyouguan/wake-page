//! 为桌面和 MCP 提供一致的静态项目检测入口。

mod inspect;
mod model;

pub use model::{ENTRY, Issue, Project, UNREADABLE};
use std::path::PathBuf;

/// 将磁盘操作移交给阻塞线程，保持界面与本机 HTTP 服务可响应。
pub async fn inspect(path: PathBuf) -> Result<Project, Issue> {
    tokio::task::spawn_blocking(move || inspect::from_path(&path))
        .await
        .map_err(|_| UNREADABLE)?
}
