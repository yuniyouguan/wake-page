//! 只统计真正的页面请求。后台就绪检测、截图和静态子资源不参与统计。

mod recorder;

use crate::error::Result;
use axum::http::{HeaderMap, Method};
use chrono::{Duration, Local};
pub use recorder::record;
use sea_orm::{DatabaseConnection, DbBackend, FromQueryResult, Statement};
use serde::Serialize;
use sha2::{Digest, Sha256};

/// 单个网站某个本地自然日的真实汇总。
#[derive(Clone, Debug, Serialize, FromQueryResult)]
#[serde(rename_all = "camelCase")]
pub struct Daily {
    /// 网站标识。
    pub site_id: String,
    /// 距离今天的天数，避免时区转换造成跨天。
    pub days_ago: i64,
    /// 同一网站每天按浏览器标识估算，跨站汇总不去重。
    pub visitors: i64,
    /// 成功加载的文档次数。
    pub views: i64,
}

/// 截图使用单独的浏览器标识，在 HTTP 入口直接排除。
pub const COVER_AGENT: &str = "WakePage-Cover/1";

/// 固定按网站、自然日、浏览器标识的 UTF-8 字节拼接，零字节分隔字段，跨版本保持同一分组。
fn visitor_key(site_id: &str, day: &str, agent: &str) -> String {
    let key = Sha256::new()
        .chain_update(site_id)
        .chain_update([0])
        .chain_update(day)
        .chain_update([0])
        .chain_update(agent)
        .finalize();
    hex::encode(key)
}

/// 进入异步队列前丢弃所有原始请求数据。
#[derive(Eq, Hash, PartialEq)]
pub struct Visit {
    day: String,
    key: String,
}

/// 同一浏览器版本的本机访客可能被合并。不保存原始 User-Agent、查询参数和 IP。
pub fn visit(method: &Method, headers: &HeaderMap, site_id: &str) -> Option<Visit> {
    let agent = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if method != Method::GET
        || agent == COVER_AGENT
        || headers
            .get("sec-fetch-dest")
            .is_some_and(|d| d != "document")
        || ["purpose", "sec-purpose"].iter().any(|h| {
            headers
                .get(*h)
                .is_some_and(|v| v.as_bytes().starts_with(b"prefetch"))
        })
    {
        return None;
    }
    let day = Local::now().date_naive().to_string();
    let key = visitor_key(site_id, &day, agent);
    Some(Visit { day, key })
}

/// 以当前本地日期为准，一次返回 30 天内所有站点的日汇总。
pub async fn report(db: &DatabaseConnection) -> Result<Vec<Daily>> {
    let today = Local::now().date_naive();
    Ok(Daily::find_by_statement(Statement::from_sql_and_values(
        DbBackend::Sqlite,
        "SELECT site_id, CAST(julianday(?) - julianday(day) AS INTEGER) AS days_ago,
        COUNT(*) AS visitors, SUM(views) AS views FROM site_daily_stats
        WHERE day BETWEEN ? AND ? GROUP BY site_id,day",
        [
            today.to_string().into(),
            (today - Duration::days(29)).to_string().into(),
            today.to_string().into(),
        ],
    ))
    .all(db)
    .await?)
}

/// 清理已超出统计时间窗的匿名分组。
pub async fn prune(db: &DatabaseConnection) -> Result<()> {
    use crate::db::entity::traffic;
    use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
    let cutoff = (Local::now().date_naive() - Duration::days(29)).to_string();
    traffic::Entity::delete_many()
        .filter(traffic::Column::Day.lt(cutoff))
        .exec(db)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 新库始终使用固定的 SHA-256 访客分组键。
    #[test]
    fn uses_the_stable_visitor_key() {
        let key = visitor_key("site_demo", "2026-12-27", "Example/1.0");
        assert_eq!(
            key,
            "85b3ca825d4bb2dc01d0138f6ec2292a1b30c0398c63fdbc96541befee3cc2e7"
        );
    }
}
