//! 已发布的迁移保持不变，按顺序追加新版本。

mod m20261227_000001_catalog;
mod m20261227_000002_activity;
mod m20261227_000003_resume;
mod m20261227_000004_interrupted_at;
mod m20261228_000005_run_events;
mod m20261228_000006_lan_access;

use sea_orm::{DatabaseConnection, TransactionTrait};
use sea_orm_migration::prelude::*;

/// 启动时只运行尚未登记的迁移。
struct Migrator;

impl MigratorTrait for Migrator {
    /// 先创建网站库，运行历史和统计通过外键引用它。
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261227_000001_catalog::Migration),
            Box::new(m20261227_000002_activity::Migration),
            Box::new(m20261227_000003_resume::Migration),
            Box::new(m20261227_000004_interrupted_at::Migration),
            Box::new(m20261228_000005_run_events::Migration),
            Box::new(m20261228_000006_lan_access::Migration),
        ]
    }
}

/// SQLite 上让版本登记和表结构在同一个事务里完成，出错保留升级前的数据库。
pub async fn apply(db: &DatabaseConnection) -> Result<(), DbErr> {
    let txn = db.begin().await?;
    Migrator::up(&txn, None).await?;
    txn.commit().await
}

#[cfg(test)]
mod tests;
