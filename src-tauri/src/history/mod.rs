//! 服务运行的低频事件归档。所有文本由界面按稳定事件码翻译，不存放 URL 参数和用户输入。

use crate::{
    db::entity::{event, run},
    error::Result,
};
use chrono::{Duration, Utc};
use sea_orm::{
    ActiveValue::Set, ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, DbErr,
    EntityTrait, QueryFilter, QueryOrder, QuerySelect, Statement, TransactionTrait,
};
use serde::Serialize;
use uuid::Uuid;

/// 一次启动尝试从预检开始就有标识，失败时也能找到历史。
#[derive(Clone, Debug)]
pub struct Run {
    /// 保留跨重启的运行标识。
    pub id: String,
    /// 从准备到退出都使用同一个网站标识。
    pub site_id: String,
    /// 启动时的操作标识，同时打开共用同一个运行。
    pub operation: String,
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
        service_key: Set("main".into()),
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
    pub fn new(site_id: &str, operation: &str) -> Self {
        Self {
            id: format!("run_{}", Uuid::new_v4().simple()),
            site_id: site_id.to_owned(),
            operation: operation.to_owned(),
        }
    }

    /// 记录启动前的站点 ID 和端口快照。
    pub async fn begin(&self, db: &DatabaseConnection, port: u16) -> Result<()> {
        let now = Utc::now().timestamp_millis();
        let txn = db.begin().await?;
        run::Entity::insert(run::ActiveModel {
            id: Set(self.id.clone()),
            site_id: Set(self.site_id.clone()),
            started_at: Set(now),
            port: Set(i32::from(port)),
            ..Default::default()
        })
        .exec(&txn)
        .await?;
        record(&txn, &self.id, Some(&self.operation), "STARTING", now).await?;
        txn.commit().await?;
        Ok(())
    }

    /// 就绪和结束都维护运行摘要，浏览器失败及截图进度只新增事件。
    pub async fn event(
        &self,
        db: &DatabaseConnection,
        operation: Option<&str>,
        code: &str,
        finished: bool,
    ) -> Result<()> {
        let txn = db.begin().await?;
        let now = Utc::now().timestamp_millis();
        if code == "READY" || finished {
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
        record(&txn, &self.id, operation, code, now).await?;
        txn.commit().await?;
        if finished {
            prune(db).await?;
        }
        Ok(())
    }
}

/// 未正常退出时保留未知结束时间，记录发现中断的时间，避免虚构运行时长。
pub async fn recover(db: &DatabaseConnection) -> Result<()> {
    let txn = db.begin().await?;
    let open = run::Entity::find()
        .filter(run::Column::Reason.is_null())
        .all(&txn)
        .await?;
    for row in open {
        record(
            &txn,
            &row.id,
            None,
            "INTERRUPTED",
            Utc::now().timestamp_millis(),
        )
        .await?;
        run::Entity::update(run::ActiveModel {
            id: Set(row.id),
            reason: Set(Some("INTERRUPTED".into())),
            ..Default::default()
        })
        .exec(&txn)
        .await?;
    }
    txn.commit().await?;
    prune(db).await
}

/// 只清理历史数据，保留 30 天内每站最近 100 次已结束的运行及最近 500 条事件。
async fn prune(db: &DatabaseConnection) -> Result<()> {
    let cutoff = (Utc::now() - Duration::days(30)).timestamp_millis();
    let txn = db.begin().await?;
    txn.execute_raw(Statement::from_sql_and_values(DbBackend::Sqlite,
        "DELETE FROM site_runs WHERE id IN (
            SELECT id FROM (SELECT id,started_at,ROW_NUMBER() OVER (PARTITION BY site_id ORDER BY started_at DESC, rowid DESC) AS n
            FROM site_runs WHERE reason IS NOT NULL) WHERE n>100 OR started_at<?)",[cutoff.into()])).await?;
    txn.execute_unprepared("DELETE FROM site_events WHERE id IN (
        SELECT id FROM (SELECT e.id,ROW_NUMBER() OVER (PARTITION BY r.site_id ORDER BY e.id DESC) AS n
        FROM site_events e JOIN site_runs r ON r.id=e.run_id) WHERE n>500)").await?;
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
