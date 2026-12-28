//! 异常中断恢复和已结束运行的留存。事件行数由数据库在每次写入时限制。

use super::record;
use crate::{db::entity::run, error::Result};
use chrono::{Duration, Utc};
use sea_orm::{
    ActiveValue::Set, ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait,
    QueryFilter, Statement, TransactionTrait,
};

/// 未正常退出时保留未知结束时间，记录发现中断的时间，避免虚构运行时长。
pub async fn recover(db: &DatabaseConnection) -> Result<()> {
    let txn = db.begin().await?;
    let now = Utc::now().timestamp_millis();
    let open = run::Entity::find()
        .filter(run::Column::Reason.is_null())
        .all(&txn)
        .await?;
    for row in open {
        record(&txn, &row.id, &row.site_id, None, "INTERRUPTED", now).await?;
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
pub(super) async fn prune(db: &DatabaseConnection, site_id: Option<&str>) -> Result<()> {
    let cutoff = (Utc::now() - Duration::days(30)).timestamp_millis();
    // 保留等值条件以使用 runs_by_site 索引，启动时才清理全库。
    let scope = if site_id.is_some() {
        "AND site_id = ?2"
    } else {
        ""
    };
    db.execute_raw(Statement::from_sql_and_values(
        DbBackend::Sqlite,
        format!(
            "WITH finished AS (
            SELECT id, site_id, rowid AS seq,
                   COALESCE(ended_at, interrupted_at, started_at) AS closed
            FROM site_runs WHERE reason IS NOT NULL {scope}
         ), ranked AS (
            SELECT id, closed, ROW_NUMBER() OVER (
                PARTITION BY site_id ORDER BY closed DESC, seq DESC
            ) AS n FROM finished
         )
         DELETE FROM site_runs WHERE id IN (
            SELECT id FROM ranked WHERE n > 100 OR closed < ?1
         )"
        ),
        std::iter::once(sea_orm::Value::from(cutoff)).chain(site_id.map(sea_orm::Value::from)),
    ))
    .await?;
    Ok(())
}
