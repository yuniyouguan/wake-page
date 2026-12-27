//! 只统计真正的页面请求。后台就绪检测、截图和静态子资源不参与统计。

use crate::error::Result;
use axum::http::{HeaderMap, Method};
use chrono::{Duration, Local};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, FromQueryResult, Statement};
use serde::Serialize;
use std::hash::{DefaultHasher, Hash, Hasher};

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

/// 同一浏览器版本的本机访客可能被合并。不保存原始 User-Agent、查询参数和 IP。
pub fn visitor(method: &Method, headers: &HeaderMap, site_id: &str) -> Option<(String, String)> {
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
    let mut key = DefaultHasher::new();
    (site_id, &day, agent).hash(&mut key);
    Some((day, format!("{:016x}", key.finish())))
}

/// 同一分组只保留一行，原子递增可避免并发刷新丢失计数。
pub async fn track(db: &DatabaseConnection, id: &str, day: String, visitor: String) -> Result<()> {
    db.execute_raw(Statement::from_sql_and_values(
        DbBackend::Sqlite,
        "INSERT INTO site_daily_stats(site_id,day,visitor,views) VALUES(?,?,?,1)
         ON CONFLICT(site_id,day,visitor) DO UPDATE SET views=views+1",
        [id.into(), day.into(), visitor.into()],
    ))
    .await?;
    Ok(())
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
