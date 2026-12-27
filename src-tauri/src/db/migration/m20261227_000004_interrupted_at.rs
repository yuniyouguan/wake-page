//! 中断的发现时间独立于事件明细保留，不能当成实际退出时间计算时长。

use sea_orm_migration::prelude::*;

/// 从旧库仍保留的中断事件回填，缺少证据时保持空值。
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    /// 沿用现有的迁移事务，不重建业务表。
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE site_runs ADD COLUMN interrupted_at INTEGER;
                 UPDATE site_runs SET interrupted_at = (
                    SELECT occurred_at FROM site_events
                    WHERE run_id = site_runs.id AND code = 'INTERRUPTED'
                    ORDER BY id DESC LIMIT 1
                 ) WHERE reason = 'INTERRUPTED'",
            )
            .await?;
        Ok(())
    }
}
