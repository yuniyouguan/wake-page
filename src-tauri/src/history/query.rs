//! 只读历史按网站索引取最后一页，服务标识和端口来自当时的运行。

use crate::{
    db::entity::{event, run},
    error::Result,
};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
use serde::Serialize;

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

/// 按网站限定查询范围。读取最新一段后正序交给时间线，不允许跨网站指定运行 ID。
pub async fn recent(db: &DatabaseConnection, site_id: &str, limit: u64) -> Result<Vec<Record>> {
    let rows = event::Entity::find()
        .find_both_related(run::Entity)
        .filter(event::Column::SiteId.eq(site_id))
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
            service_key: run.service_key,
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
