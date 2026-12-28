//! 应用用例组合网站库、服务与历史。桌面和 MCP 都只持有同一个实例。

mod control;
mod cover;
mod edit;
mod launch;
mod operation;
mod session;
#[cfg(test)]
mod tests;

use cover::Capture;
pub use operation::{Action, Operation};

use crate::{
    catalog::{self, Category, Site},
    changes::{Change, Signals},
    covers::Cache,
    db,
    error::Result,
    history::{self, End},
    runtime::{Live, Registry},
    statistics,
};
use sea_orm::{DatabaseConnection, TransactionTrait};
use serde::Serialize;
use std::{
    path::Path,
    sync::{Arc, Mutex},
};
use tokio::{sync::mpsc, task::JoinSet};
use tokio_util::{sync::CancellationToken, task::TaskTracker};

/// 即使网站库初始化失败，桌面诊断、静态检测和 Skill 仍可独立使用。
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
    pub live: Live,
}

/// 网站与分类从同一个数据库快照读取，封面只在桌面端附加。
pub struct Snapshot {
    pub sites: Vec<Summary>,
    pub categories: Vec<Category>,
}

/// 同一应用进程拥有一个数据库连接池和一套服务注册表。
pub struct Library {
    /// 数据库初始化时完成 schema 创建。
    pub(crate) db: DatabaseConnection,
    /// 变更广播和降级通知。
    pub(crate) changes: Signals,
    /// 每站独立的控制对象。
    pub(crate) slots: Registry,
    /// 退出时拒绝新任务。
    pub(crate) closing: CancellationToken,
    /// 已接收的配置写入在关停时完成，不影响正常读写并发。
    edits: TaskTracker,
    /// 已提交的短期操作，可按 ID 复查。
    operations: Mutex<operation::Operations>,
    /// 在桌面使用系统浏览器，测试使用可控的打开结果。
    browser: fn(&str) -> Result<()>,
    /// 封面文件目录。
    pub covers: Cache,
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
        let slots = Registry::default();
        for id in catalog::ids(&db).await? {
            slots.register(id);
        }
        let changes = Signals::default();
        changes.recorded(Change::History, history::recover(&db).await);
        changes.recorded(Change::Traffic, statistics::prune(&db).await);
        Ok(Arc::new(Self {
            db,
            changes,
            slots,
            closing: CancellationToken::new(),
            edits: TaskTracker::new(),
            operations: Mutex::default(),
            browser,
            covers: Cache(root.join("cache/covers")),
            captures,
        }))
    }

    /// 运行状态来自进程内的注册表，查询网站本身无需读取封面目录。
    pub fn summary(&self, site: Site) -> Summary {
        let live = self.slots.snapshot(&site.id);
        Summary { site, live }
    }

    /// 只在读取持久化配置时占用连接，投影实时状态前归还。
    pub async fn snapshot(&self) -> Result<Snapshot> {
        let txn = self.db.begin().await?;
        let rows = catalog::list(&txn).await?;
        let categories = catalog::categories::list(&txn).await?;
        txn.commit().await?;
        let sites = rows.into_iter().map(|site| self.summary(site)).collect();
        Ok(Snapshot { sites, categories })
    }

    /// 返回指定网站的最新配置和状态。
    pub async fn get(&self, id: &str) -> Result<Summary> {
        Ok(self.summary(catalog::get(&self.db, id).await?))
    }

    /// 退出与隐藏窗口分开处理。各站并行释放监听器，等统计和已接收的修改写完。
    pub async fn shutdown(self: &Arc<Self>) {
        self.closing.cancel();
        self.edits.close();
        let mut stops = JoinSet::new();
        for slot in self.slots.all() {
            if slot
                .instance
                .try_lock()
                .is_ok_and(|instance| instance.is_none())
            {
                continue;
            }
            let app = self.clone();
            stops.spawn(async move {
                let mut instance = slot.instance.lock().await;
                app.stop(&slot, &mut instance, End::Shutdown, None).await;
            });
        }
        while let Some(result) = stops.join_next().await {
            if result.is_err() {
                log::warn!("站点关停任务异常结束");
            }
        }
        self.edits.wait().await;
    }

    fn accepting(&self) -> Result<()> {
        if self.closing.is_cancelled() {
            return Err(crate::error::CANCELLED);
        }
        Ok(())
    }
}
