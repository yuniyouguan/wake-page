//! 桌面端静态入口检测与原生文件选择。

use crate::project::{self, Issue, Project, UNREADABLE};
use std::path::PathBuf;
use tauri_plugin_dialog::DialogExt;

/// 路径和标题由共享检测逻辑统一处理。
#[tauri::command]
pub async fn inspect_project(path: PathBuf) -> Result<Project, Issue> {
    project::inspect(path).await
}

/// 只向本机用户显示原生文件选择器，取消时不改变表单。
#[tauri::command]
pub async fn choose_index(window: tauri::WebviewWindow) -> Result<Option<PathBuf>, Issue> {
    let file = tokio::task::spawn_blocking(move || {
        window
            .dialog()
            .file()
            .set_parent(&window)
            .add_filter("HTML", &["html"])
            .blocking_pick_file()
    })
    .await
    .map_err(|_| UNREADABLE)?;
    file.map(|file| file.into_path().map_err(|_| UNREADABLE))
        .transpose()
}
