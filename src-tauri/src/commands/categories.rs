//! 分类修改在提交后统一发送快照更新。

use crate::{
    app::Backend,
    catalog::{CategoryDraft, categories},
    error::Result,
    runtime::Change,
};
use tauri::State;

/// 保存自定义图标、颜色及分类名称。
#[tauri::command]
pub async fn save_category(state: State<'_, Backend>, input: CategoryDraft) -> Result<()> {
    let app = state.library()?;
    categories::save(&app.db, input).await?;
    app.changes.send(Change::Sites);
    Ok(())
}

/// 拖动与键盘排序使用同一个事务。
#[tauri::command]
pub async fn reorder_categories(state: State<'_, Backend>, ids: Vec<String>) -> Result<()> {
    let app = state.library()?;
    categories::reorder(&app.db, ids).await?;
    app.changes.send(Change::Sites);
    Ok(())
}

/// 移除分类，将相关网站归入未分类。
#[tauri::command]
pub async fn remove_category(state: State<'_, Backend>, id: String) -> Result<()> {
    let app = state.library()?;
    categories::remove(&app.db, id).await?;
    app.changes.send(Change::Sites);
    Ok(())
}
