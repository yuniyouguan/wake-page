//! 升级时从空名单开始，避免用旧日志推断用户希望启动的网站。

use sea_orm_migration::prelude::*;

/// 仅持久化网站 ID，不缓存磁盘路径、进程或旧的监听地址。
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    /// 与网站共用生命周期，移除登记后不再参与恢复。
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE site_resume (
                    site_id TEXT PRIMARY KEY NOT NULL REFERENCES sites(id) ON DELETE CASCADE
                )",
            )
            .await?;
        Ok(())
    }
}
