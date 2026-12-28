//! 桌面网站操作。调用与 MCP 相同的应用服务，界面只能通过 ID 引用登记的网站。

use crate::{
    app::{Action, Backend, Summary},
    catalog::{self, Category, Import, ImportResult, ServiceOptions, ServiceOptionsPatch, Update},
    error::Result,
    history::{self, Record},
    statistics::{self, Daily},
};
use serde::Serialize;
use tauri::State;

/// 启动时、恢复连接及用户操作后使用同一快照。
#[derive(Serialize)]
pub struct Snapshot {
    /// 全部网站及实时状态。
    sites: Vec<SiteCard>,
    /// 自定义与内置分类。
    categories: Vec<Category>,
}

/// 只有桌面卡片需要显示封面和截图时间。
#[derive(Serialize)]
struct SiteCard {
    /// 桌面和 MCP 共用的配置与运行状态。
    #[serde(flatten)]
    summary: Summary,
    /// 文件修改时间既用于展示，也用于让前端缓存失效。
    cover: Option<u64>,
}

/// 查数据库和内存实例，仅返回展示所需的数据。
#[tauri::command]
pub async fn library_snapshot(state: State<'_, Backend>) -> Result<Snapshot> {
    let app = state.library()?;
    let (snapshot, mut versions) = tokio::join!(app.snapshot(), app.covers.versions());
    let snapshot = snapshot?;
    let sites = snapshot
        .sites
        .into_iter()
        .map(|summary| SiteCard {
            cover: versions.remove(&summary.site.id),
            summary,
        })
        .collect();
    Ok(Snapshot {
        sites,
        categories: snapshot.categories,
    })
}

/// 用户确认后执行真实登记。
#[tauri::command]
pub async fn import_site(state: State<'_, Backend>, input: Import) -> Result<ImportResult> {
    state.library()?.import(input).await
}

/// 只保存当前表单中明确可编辑的字段。
#[tauri::command]
pub async fn update_site(state: State<'_, Backend>, input: Update) -> Result<()> {
    state.library()?.update(input).await
}

/// 修改静态服务网络配置。运行中的网站会短暂停止并按新配置恢复。
#[tauri::command]
pub async fn set_site_access(
    state: State<'_, Backend>,
    site_id: String,
    options: ServiceOptions,
) -> Result<()> {
    state
        .library()?
        .set_service_options(
            &site_id,
            ServiceOptionsPatch {
                allow_lan: options.allow_lan,
                header_timeout_seconds: Some(options.header_timeout_seconds),
                max_connections: Some(options.max_connections),
                max_connections_per_peer: Some(options.max_connections_per_peer),
            },
        )
        .await
}

/// 在停止受管服务后清理登记。
#[tauri::command]
pub async fn remove_site(state: State<'_, Backend>, id: String) -> Result<()> {
    state.library()?.remove(&id).await
}

/// 拖动和键盘操作共用收藏列表。
#[tauri::command]
pub async fn save_favorites(state: State<'_, Backend>, ids: Vec<String>) -> Result<()> {
    state.library()?.save_favorites(ids).await
}

/// 桌面端可直接等待异步命令，执行中的状态由原生事件推送。
#[tauri::command]
pub async fn control_site(state: State<'_, Backend>, id: String, action: Action) -> Result<()> {
    state.library()?.control(&id, action).await
}

/// 只读取当前网站的受管事件。
#[tauri::command]
pub async fn site_logs(state: State<'_, Backend>, id: String) -> Result<Vec<Record>> {
    history::recent(&state.library()?.db, &id, 500).await
}

/// 仅读已聚合的每日数据。
#[tauri::command]
pub async fn daily_traffic(state: State<'_, Backend>) -> Result<Vec<Daily>> {
    statistics::report(&state.library()?.db).await
}

/// 重新截图时保持旧封面直到新文件完整落盘。
#[tauri::command]
pub async fn refresh_cover(state: State<'_, Backend>, id: String) -> Result<()> {
    state.library()?.queue_cover(&id)
}

/// 验证 ID 属于已登记网站，再返回二进制图像，禁止任意本地路径。
#[tauri::command]
pub async fn read_cover(state: State<'_, Backend>, id: String) -> Result<tauri::ipc::Response> {
    let data = state.library()?.read_cover(&id).await?;
    Ok(tauri::ipc::Response::new(data))
}

/// 使用系统文件管理器定位已登记的入口，不向前端开放任意路径执行。
#[tauri::command]
pub async fn open_site_folder(state: State<'_, Backend>, id: String) -> Result<()> {
    let site = catalog::get(&state.library()?.db, &id).await?;
    let entry = std::path::Path::new(&site.folder).join(site.entry);
    tokio::task::spawn_blocking(move || tauri_plugin_opener::reveal_item_in_dir(entry))
        .await
        .ok()
        .and_then(|r| r.ok())
        .ok_or(crate::error::Issue::new(
            "FOLDER_FAILED",
            "无法在文件管理器中定位入口，请检查路径。",
        ))
}

/// 清理站点的已结束运行，保留当前实例和汇总访问数据。
#[tauri::command]
pub async fn clear_site_history(state: State<'_, Backend>, id: String) -> Result<()> {
    state.library()?.clear_history(&id).await
}
