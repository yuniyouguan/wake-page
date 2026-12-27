//! 桌面端静态入口检测与原生文件选择。

use crate::error::Issue;
use crate::project::{self, Project, Scope, UNREADABLE};
use std::path::PathBuf;
use tauri_plugin_dialog::DialogExt;

/// 路径和标题由共享检测逻辑统一处理。
#[tauri::command]
pub async fn inspect_project(path: PathBuf, entry: Option<String>) -> Result<Project, Issue> {
    project::inspect(path, entry).await
}

/// 原生对话框区分单文件和目录授权，取消选择时保留表单原值。
#[tauri::command]
pub async fn choose_project(
    window: tauri::WebviewWindow,
    scope: Scope,
) -> Result<Option<PathBuf>, Issue> {
    let selected = tokio::task::spawn_blocking(move || {
        let dialog = window.dialog().file().set_parent(&window);
        match scope {
            Scope::File => dialog.add_filter("HTML", &["html"]).blocking_pick_file(),
            Scope::Directory => dialog.blocking_pick_folder(),
        }
    })
    .await
    .map_err(|_| UNREADABLE)?;
    selected
        .map(|source| source.into_path().map_err(|_| UNREADABLE))
        .transpose()
}
