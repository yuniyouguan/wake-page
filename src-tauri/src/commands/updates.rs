//! 界面只确认已展示的版本，不提供安装包地址、文件路径或签名。

use crate::updates::{self, Failure, Progress, Release};
use serde::Serialize;
use tauri::{AppHandle, State, ipc::Channel};
use tokio::sync::Mutex;

#[derive(Default)]
pub struct Pending(Mutex<Option<Release>>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Available {
    version: String,
    notes: Option<String>,
    notes_zh: Option<String>,
}

#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    pending: State<'_, Pending>,
) -> Result<Option<Available>, Failure> {
    let mut pending = pending.0.try_lock().map_err(|_| Failure::Busy)?;
    *pending = updates::check(&app).await?;
    Ok(pending.as_ref().map(|item| Available {
        version: item.update.version.clone(),
        notes: item.update.body.clone(),
        notes_zh: item.update.raw_json["notes_zh"].as_str().map(str::to_owned),
    }))
}

#[tauri::command]
pub async fn install_update(
    pending: State<'_, Pending>,
    version: String,
    progress: Channel<Progress>,
) -> Result<(), Failure> {
    let pending = pending.0.try_lock().map_err(|_| Failure::Busy)?;
    let release = pending
        .as_ref()
        .filter(|item| item.update.version == version)
        .ok_or(Failure::Changed)?;
    release
        .install(|event| {
            let _ = progress.send(event);
        })
        .await
}
