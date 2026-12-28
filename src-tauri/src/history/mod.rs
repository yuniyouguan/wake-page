//! 服务运行的低频事件归档。所有文本由界面按稳定事件码翻译，不存放 URL 参数和用户输入。

mod maintenance;
mod query;

pub use maintenance::recover;
pub use query::{Record, clear_finished, recent};

use crate::{
    catalog::Site,
    db::entity::{event, run},
    error::{Issue, Result},
};
use chrono::Utc;
use sea_orm::{
    ActiveValue::Set, ConnectionTrait, DatabaseConnection, EntityTrait, TransactionTrait,
};

/// 一次启动尝试从预检开始就有标识，失败时也能找到历史。
#[derive(Debug)]
pub struct Run {
    /// 保留跨重启的运行标识。
    pub id: String,
    /// 从准备到退出都使用同一个网站标识。
    pub site_id: String,
    /// 使用本次启动时的服务标识和端口，后续配置修改不影响历史。
    service_key: String,
    /// 本次尝试的监听端口。
    port: u16,
    /// 启动时的操作标识，同时打开共用同一个运行。
    operation: String,
}

/// 运行终止原因决定是否保留登录恢复资格，以及结束时写入的事件。
#[derive(Clone, Copy, PartialEq)]
pub enum End {
    /// 用户主动停止、移除或重启。
    Stopped,
    /// 唤页退出时保留上次就绪的网站。
    Shutdown,
    /// 启动未完成、取消或服务意外退出。
    Failed(Issue),
}

/// 就绪和终止会改变运行摘要，浏览器和封面的结果只影响各自的事件。
#[derive(Clone, Copy)]
pub enum Event {
    /// HTTP 就绪检查已通过。
    Ready,
    /// 系统是否接受了浏览器打开请求。
    Browser(Result<()>),
    /// 新封面已存入缓存。
    CoverReady,
    /// 本次未能生成封面，原图保持可用。
    CoverFailed,
    /// 终止时必须同时提供结束原因。
    Ended(End),
}

/// 记录启动、就绪与退出，共享同一事务写入历史摘要和事件。
async fn record(
    db: &impl ConnectionTrait,
    run_id: &str,
    site_id: &str,
    op: Option<&str>,
    code: &str,
    now: i64,
) -> Result<()> {
    let level = match code {
        "STARTING" | "READY" | "OPENED" | "STOPPED" | "SHUTDOWN" | "COVER_READY" => "info",
        "INTERRUPTED" | "CANCELLED" | "COVER_FAILED" => "warn",
        _ => "error",
    };
    event::Entity::insert(event::ActiveModel {
        run_id: Set(run_id.into()),
        site_id: Set(site_id.into()),
        operation_id: Set(op.map(String::from)),
        occurred_at: Set(now),
        level: Set(level.into()),
        code: Set(code.into()),
        ..Default::default()
    })
    .exec(db)
    .await?;
    Ok(())
}

impl Run {
    /// 即使预检找不到项目也记录本次尝试。历史故障由调用方提示，不阻塞实际托管。
    pub fn new(id: String, site: &Site, operation: &str) -> Self {
        Self {
            id,
            site_id: site.id.clone(),
            service_key: site.service.key.clone(),
            port: site.service.port,
            operation: operation.to_owned(),
        }
    }

    /// 记录启动前的站点 ID 和端口快照。
    pub async fn begin(&self, db: &DatabaseConnection) -> Result<()> {
        let now = Utc::now().timestamp_millis();
        let txn = db.begin().await?;
        run::Entity::insert(run::ActiveModel {
            id: Set(self.id.clone()),
            site_id: Set(self.site_id.clone()),
            service_key: Set(self.service_key.clone()),
            started_at: Set(now),
            port: Set(i32::from(self.port)),
            ..Default::default()
        })
        .exec(&txn)
        .await?;
        record(
            &txn,
            &self.id,
            &self.site_id,
            Some(&self.operation),
            "STARTING",
            now,
        )
        .await?;
        txn.commit().await?;
        Ok(())
    }

    /// 就绪和结束都维护运行摘要，浏览器失败及截图进度只新增事件。
    pub async fn event(
        &self,
        db: &DatabaseConnection,
        operation: Option<&str>,
        event: Event,
    ) -> Result<()> {
        let code = match event {
            Event::Ready => "READY",
            Event::Browser(Ok(())) => "OPENED",
            Event::CoverReady => "COVER_READY",
            Event::CoverFailed => "COVER_FAILED",
            Event::Ended(End::Stopped) => "STOPPED",
            Event::Ended(End::Shutdown) => "SHUTDOWN",
            Event::Browser(Err(error)) | Event::Ended(End::Failed(error)) => error.code,
        };
        let now = Utc::now().timestamp_millis();
        let mut row = run::ActiveModel {
            id: Set(self.id.clone()),
            ..Default::default()
        };
        match event {
            Event::Ready => row.ready_at = Set(Some(now)),
            Event::Ended(_) => {
                row.ended_at = Set(Some(now));
                row.reason = Set(Some(code.into()));
            }
            // 浏览器和封面事件只追加一条记录，无需另开读写事务。
            _ => return record(db, &self.id, &self.site_id, operation, code, now).await,
        }
        let txn = db.begin().await?;
        run::Entity::update(row).exec(&txn).await?;
        record(&txn, &self.id, &self.site_id, operation, code, now).await?;
        txn.commit().await?;
        if matches!(event, Event::Ended(_)) {
            maintenance::prune(db, Some(&self.site_id)).await?;
        }
        Ok(())
    }
}
