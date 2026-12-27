//! 按运行保留低频事件，按网站和本地日期汇总访问。

use sea_orm_migration::prelude::*;

/// 历史记录独立于当前进程持有的服务句柄。
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    /// 时间戳以毫秒保存，统计只留每日匿名分组和计数。
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
            CREATE TABLE site_runs (
                id TEXT PRIMARY KEY NOT NULL,
                site_id TEXT NOT NULL REFERENCES sites(id) ON DELETE CASCADE,
                started_at INTEGER NOT NULL,
                ready_at INTEGER,
                ended_at INTEGER,
                reason TEXT,
                port INTEGER NOT NULL
            );
            CREATE INDEX runs_by_site ON site_runs(site_id, started_at DESC);
            CREATE TABLE site_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                run_id TEXT NOT NULL REFERENCES site_runs(id) ON DELETE CASCADE,
                service_key TEXT NOT NULL,
                operation_id TEXT,
                occurred_at INTEGER NOT NULL,
                level TEXT NOT NULL,
                code TEXT NOT NULL
            );
            CREATE INDEX events_by_run ON site_events(run_id, id DESC);
            CREATE TABLE site_daily_stats (
                site_id TEXT NOT NULL REFERENCES sites(id) ON DELETE CASCADE,
                day TEXT NOT NULL,
                visitor TEXT NOT NULL,
                views INTEGER NOT NULL,
                PRIMARY KEY(site_id, day, visitor)
            );
            CREATE INDEX traffic_by_day ON site_daily_stats(day);
        "#,
            )
            .await?;
        Ok(())
    }
}
