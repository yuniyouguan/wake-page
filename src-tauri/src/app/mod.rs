//! 应用用例组合网站库、服务与历史。桌面和 MCP 都只持有同一个实例。

mod launch;
mod operation;
mod session;
#[cfg(test)]
mod tests;

pub use operation::{Action, Operation};

use crate::{
    catalog::{self, Import, ImportResult, Site, Update},
    db,
    error::{CANCELLED, Issue, RUNNING, Result},
    history,
    runtime::{Change, Live, Registry, Signals},
    statistics,
};
use sea_orm::DatabaseConnection;
use serde::Serialize;
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

/// 即使网站库迁移失败，桌面诊断、静态检测和 Skill 仍可独立使用。
#[derive(Clone)]
pub struct Backend(pub Result<Arc<Library>>);

impl Backend {
    /// 在需要真实网站数据的入口返回初始化错误。
    pub fn library(&self) -> Result<&Arc<Library>> {
        self.0.as_ref().map_err(|e| *e)
    }
}

/// 供卡片、工具和列表共用的运行时视图，不将瞬时状态落入网站表。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    /// 已保存的站点配置。
    #[serde(flatten)]
    pub site: Site,
    /// 当前启动进度。
    #[serde(flatten)]
    pub live: Live,
    /// 可供界面读取的本地封面版本。
    pub cover: Option<u64>,
}

/// 截图任务只接受运行模块产生的地址和 ID，外部无法传入任意 URL。
pub struct Capture {
    /// 不再运行或已删除时，丢弃旧任务的截图。
    pub site_id: String,
    /// 将任务关联到正确的运行。
    pub run_id: String,
    /// 主服务就绪地址。
    pub url: String,
}

/// 同一应用进程拥有一个数据库连接池和一套服务注册表。
pub struct Library {
    /// 数据库初始化时完成迁移。
    pub db: DatabaseConnection,
    /// 变更广播和降级通知。
    pub changes: Signals,
    /// 每站独立的控制对象。
    pub(crate) slots: Registry,
    /// 退出时拒绝新任务。
    pub(crate) closing: CancellationToken,
    /// 已提交的短期操作，可按 ID 复查。
    operations: Mutex<VecDeque<Operation>>,
    /// 在桌面使用系统浏览器，测试使用可控的打开结果。
    browser: fn(&str) -> Result<()>,
    /// 封面文件目录。
    pub covers: PathBuf,
    /// 单一消费者顺序渲染，避免并发创建大量 WebView。
    captures: Option<mpsc::Sender<Capture>>,
}

impl Library {
    /// 首次启动只创建空网站库。不把开发时的示例导入用户数据。
    pub async fn load(
        root: &Path,
        browser: fn(&str) -> Result<()>,
        captures: Option<mpsc::Sender<Capture>>,
    ) -> Result<Arc<Self>> {
        let db = db::connect(&root.join("data")).await?;
        let changes = Signals::default();
        changes.recorded(history::recover(&db).await);
        changes.recorded(statistics::prune(&db).await);
        Ok(Arc::new(Self {
            db,
            changes,
            slots: Registry::default(),
            closing: CancellationToken::new(),
            operations: Mutex::default(),
            browser,
            covers: root.join("cache/covers"),
            captures,
        }))
    }

    /// 根据数据库返回的合法 ID 读取缓存版本，删除或手动刷新后会改变。
    pub async fn summary(&self, site: Site) -> Summary {
        let live = self.slots.slot(&site.id).snapshot();
        let cover = tokio::fs::metadata(self.covers.join(format!("{}.webp", site.id)))
            .await
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|d| d.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64);
        Summary { site, live, cover }
    }

    /// 首次挂载和重新连接时拉取完整快照。
    pub async fn list(&self) -> Result<Vec<Summary>> {
        let rows = catalog::list(&self.db).await?;
        let mut sites = Vec::with_capacity(rows.len());
        for site in rows {
            sites.push(self.summary(site).await);
        }
        Ok(sites)
    }

    /// 返回指定网站的最新配置和状态。
    pub async fn get(&self, id: &str) -> Result<Summary> {
        Ok(self.summary(catalog::get(&self.db, id).await?).await)
    }

    /// 先完成数据库提交，再通知桌面。重复导入不覆盖自定义字段。
    pub async fn import(&self, input: Import) -> Result<ImportResult> {
        if self.closing.is_cancelled() {
            return Err(CANCELLED);
        }
        let saved = catalog::import(&self.db, input).await?;
        if saved.created {
            self.changes.send(Change::Sites);
        }
        Ok(saved)
    }

    /// 运行中只修改展示信息。停机重新定位后原封面不再代表当前入口。
    pub async fn update(&self, draft: Update) -> Result<()> {
        let id = draft.id.clone();
        let slot = self.slots.slot(&id);
        let instance = slot.instance.lock().await;
        let moved = draft.path.is_some();
        if instance.is_some() && (moved || draft.port.is_some()) {
            return Err(RUNNING);
        }
        catalog::update(&self.db, draft).await?;
        if moved {
            self.clear_cover(&id).await;
        }
        if instance.is_none() {
            slot.publish(Live::default(), &self.changes);
        } else {
            self.changes.send(Change::Sites);
        }
        Ok(())
    }

    /// 停止受管服务后仅清理唤页登记及对应缓存，保留用户项目。
    pub async fn remove(&self, id: &str) -> Result<()> {
        let slot = self.slots.slot(id);
        slot.cancel_pending();
        let mut instance = slot.instance.lock().await;
        let site = catalog::get(&self.db, id).await?;
        self.stop(&slot, &mut instance, "STOPPED", None).await;
        catalog::remove(&self.db, &site.id).await?;
        self.clear_cover(&site.id).await;
        self.slots.forget(&site.id);
        self.changes.send(Change::Sites);
        Ok(())
    }

    /// 仅处理应用自己的缓存文件。
    async fn clear_cover(&self, id: &str) {
        if let Err(e) = tokio::fs::remove_file(self.covers.join(format!("{id}.webp"))).await
            && e.kind() != std::io::ErrorKind::NotFound
        {
            log::warn!("封面清理失败 {:?}", e.kind());
        }
    }

    /// 封面独立于服务就绪结果，刷新请求也只能针对当前运行实例。
    pub fn queue_cover(&self, id: &str, live: &Live) -> Result<()> {
        let (Some(url), Some(run_id)) = (&live.url, &live.run_id) else {
            return Err(Issue::new("NOT_RUNNING", "请先启动网站再刷新封面。"));
        };
        let permit = self
            .captures
            .as_ref()
            .and_then(|tx| tx.try_reserve().ok())
            .ok_or(Issue::new("COVER_FAILED", "封面暂时无法生成，请稍后重试。"))?;
        if self.slots.slot(id).set_capture(run_id, true, false) {
            permit.send(Capture {
                site_id: id.to_owned(),
                run_id: run_id.clone(),
                url: url.clone(),
            });
            self.changes.send(Change::Cover);
        }
        Ok(())
    }

    /// 退出与隐藏窗口分开处理。逐个等待实例和统计写入完成。
    pub async fn shutdown(&self) {
        self.closing.cancel();
        let slots = self.slots.all();
        for slot in slots {
            let mut instance = slot.instance.lock().await;
            self.stop(&slot, &mut instance, "SHUTDOWN", None).await;
        }
    }
}
