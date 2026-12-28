//! 网站服务的局域网监听开关，旧记录保持回环监听。

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE site_services ADD COLUMN allow_lan BOOLEAN NOT NULL DEFAULT FALSE",
            )
            .await?;
        Ok(())
    }
}
