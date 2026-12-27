//! 服务运行的低频事件归档。所有文本由界面按稳定事件码翻译，不存放 URL 参数和用户输入。

use crate::{
    catalog::{MAIN_SERVICE, Site},
    db::entity::{event, run},
    error::{Issue, Result},
};
use chrono::{Duration, Utc};
use sea_orm::{
    ActiveValue::Set, ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, DbErr,
    EntityTrait, QueryFilter, QueryOrder, QuerySelect, Statement, TransactionTrait,
};
use serde::Serialize;
use uuid::Uuid;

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
    pub operation: String,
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

/// 前端和 MCP 均只读取指定网站的脱敏事件。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    /// 按序号稳定排序，避免同一毫秒的事件乱序。
    pub id: i64,
    /// 所属运行。
    pub run_id: String,
    /// 服务标识。
    pub service_key: String,
    /// 触发操作标识，非用户触发的事件可以为空。
    pub operation_id: Option<String>,
    /// 事件发生时间。
    pub time: i64,
    /// 日志级别。
    pub level: String,
    /// 事件或错误码。
    pub code: String,
    /// 当时的端口。
    pub port: i32,
}

/// 记录启动、就绪与退出，共享同一事务写入历史摘要和事件。
async fn record(
    db: &impl ConnectionTrait,
    run_id: &str,
    service_key: &str,
    op: Option<&str>,
    code: &str,
    now: i64,
) -> std::result::Result<(), DbErr> {
    let level = match code {
        "STARTING" | "READY" | "OPENED" | "STOPPED" | "SHUTDOWN" | "COVER_READY" => "info",
        "INTERRUPTED" | "CANCELLED" | "COVER_FAILED" => "warn",
        _ => "error",
    };
    event::Entity::insert(event::ActiveModel {
        run_id: Set(run_id.into()),
        service_key: Set(service_key.into()),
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
    pub fn new(site: &Site, operation: &str) -> Self {
        Self {
            id: format!("run_{}", Uuid::new_v4().simple()),
            site_id: site.id.clone(),
            service_key: site.service_key.clone(),
            port: site.port,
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
            started_at: Set(now),
            port: Set(i32::from(self.port)),
            ..Default::default()
        })
        .exec(&txn)
        .await?;
        record(
            &txn,
            &self.id,
            &self.service_key,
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
        let txn = db.begin().await?;
        let now = Utc::now().timestamp_millis();
        let finished = matches!(event, Event::Ended(_));
        if matches!(event, Event::Ready) || finished {
            let mut row = run::ActiveModel {
                id: Set(self.id.clone()),
                ..Default::default()
            };
            if finished {
                row.ended_at = Set(Some(now));
                row.reason = Set(Some(code.into()));
            } else {
                row.ready_at = Set(Some(now));
            }
            run::Entity::update(row).exec(&txn).await?;
        }
        record(&txn, &self.id, &self.service_key, operation, code, now).await?;
        txn.commit().await?;
        if finished {
            prune(db, Some(&self.site_id)).await?;
        }
        Ok(())
    }
}

/// 未正常退出时保留未知结束时间，记录发现中断的时间，避免虚构运行时长。
pub async fn recover(db: &DatabaseConnection) -> Result<()> {
    let txn = db.begin().await?;
    let now = Utc::now().timestamp_millis();
    let open = run::Entity::find()
        .filter(run::Column::Reason.is_null())
        .all(&txn)
        .await?;
    for row in open {
        record(&txn, &row.id, MAIN_SERVICE, None, "INTERRUPTED", now).await?;
        run::Entity::update(run::ActiveModel {
            id: Set(row.id),
            reason: Set(Some("INTERRUPTED".into())),
            interrupted_at: Set(Some(now)),
            ..Default::default()
        })
        .exec(&txn)
        .await?;
    }
    txn.commit().await?;
    prune(db, None).await
}

/// 结束时只清理本站，启动恢复时清理全库。仅旧库缺失中断事件时沿用开始时间。
async fn prune(db: &DatabaseConnection, site_id: Option<&str>) -> Result<()> {
    let cutoff = (Utc::now() - Duration::days(30)).timestamp_millis();
    let txn = db.begin().await?;
    txn.execute_raw(Statement::from_sql_and_values(
        DbBackend::Sqlite,
        "WITH finished AS (
            SELECT id, site_id, rowid AS seq,
                   COALESCE(ended_at, interrupted_at, started_at) AS closed
            FROM site_runs WHERE reason IS NOT NULL AND (?1 IS NULL OR site_id = ?1)
         ), ranked AS (
            SELECT id, closed, ROW_NUMBER() OVER (
                PARTITION BY site_id ORDER BY closed DESC, seq DESC
            ) AS n FROM finished
         )
         DELETE FROM site_runs WHERE id IN (
            SELECT id FROM ranked WHERE n > 100 OR closed < ?2
         )",
        [site_id.into(), cutoff.into()],
    ))
    .await?;
    txn.execute_raw(Statement::from_sql_and_values(
        DbBackend::Sqlite,
        "DELETE FROM site_events WHERE id IN (
            SELECT id FROM (
                SELECT e.id, ROW_NUMBER() OVER (PARTITION BY r.site_id ORDER BY e.id DESC) AS n
                FROM site_events e JOIN site_runs r ON r.id = e.run_id
                WHERE ?1 IS NULL OR r.site_id = ?1
            ) WHERE n > 500
         )",
        [site_id.into()],
    ))
    .await?;
    txn.commit().await?;
    Ok(())
}

/// 按网站限定查询范围。读取最新一段后正序交给时间线，不允许跨网站指定运行 ID。
pub async fn recent(db: &DatabaseConnection, site_id: &str, limit: u64) -> Result<Vec<Record>> {
    let rows = event::Entity::find()
        .find_both_related(run::Entity)
        .filter(run::Column::SiteId.eq(site_id))
        .order_by_desc(event::Column::Id)
        .limit(limit.min(500))
        .all(db)
        .await?;
    Ok(rows
        .into_iter()
        .rev()
        .map(|(row, run)| Record {
            id: row.id,
            port: run.port,
            run_id: row.run_id,
            service_key: row.service_key,
            operation_id: row.operation_id,
            time: row.occurred_at,
            level: row.level,
            code: row.code,
        })
        .collect())
}

/// 只清理已经结束的运行，活动实例的事件仍可继续写入和查询。
pub async fn clear_finished(db: &DatabaseConnection, site_id: &str) -> Result<()> {
    run::Entity::delete_many()
        .filter(run::Column::SiteId.eq(site_id))
        .filter(run::Column::Reason.is_not_null())
        .exec(db)
        .await?;
    Ok(())
}
