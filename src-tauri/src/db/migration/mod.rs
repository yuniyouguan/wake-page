//! 已发布的迁移保持不变，按顺序追加新版本。

mod m20261227_000001_catalog;
mod m20261227_000002_activity;
mod m20261227_000003_resume;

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
mod tests {
    use super::*;
    use crate::catalog::categories;
    use sea_orm::{ConnectionTrait, Database};

    /// 第二步建表中断时，既不能破坏已有分类，也不能留下阻碍下次重试的半套新表。
    #[tokio::test]
    async fn failed_upgrade_can_retry_without_losing_user_data() {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        Migrator::up(&db, Some(1)).await.unwrap();
        db.execute_unprepared(
            "UPDATE categories SET name='常用工具' WHERE id='tools';
            CREATE TABLE site_events (conflict INTEGER)",
        )
        .await
        .unwrap();
        let schema = SchemaManager::new(&db);
        assert!(apply(&db).await.is_err());
        assert!(!schema.has_table("site_runs").await.unwrap());
        assert!(!schema.has_table("site_resume").await.unwrap());
        db.execute_unprepared("DROP TABLE site_events")
            .await
            .unwrap();
        apply(&db).await.unwrap();
        assert!(schema.has_table("site_daily_stats").await.unwrap());
        assert!(schema.has_table("site_resume").await.unwrap());
        assert_eq!(
            categories::list(&db).await.unwrap()[0].name.as_deref(),
            Some("常用工具")
        );
    }
}
