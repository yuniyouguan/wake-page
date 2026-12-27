//! 已发布的迁移保持不变，按顺序追加新版本。

mod m20261227_000001_catalog;
mod m20261227_000002_activity;
mod m20261227_000003_resume;
mod m20261227_000004_interrupted_at;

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
    use crate::{catalog::categories, db::entity::run, history};
    use sea_orm::{ConnectionTrait, Database, EntityTrait};

    /// 旧库的中断时间由事件回填。事件滚动淘汰后仍保留刚发现的中断，不虚构结束时间。
    #[tokio::test]
    async fn upgrade_keeps_recent_interruptions_and_expires_old_runs() {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        Migrator::up(&db, Some(3)).await.unwrap();
        db.execute_unprepared(
            "INSERT INTO sites(id,name,root_path,entry,created_at,updated_at)
             VALUES ('a','旧站','demo','index.html',0,0);
             INSERT INTO site_runs(id,site_id,started_at,ended_at,reason,port) VALUES
                ('recent','a',0,NULL,'INTERRUPTED',5000),
                ('old','a',0,1,'STOPPED',5000);
             INSERT INTO site_events(run_id,service_key,occurred_at,level,code)
             VALUES ('recent','main',unixepoch()*1000,'warn','INTERRUPTED')",
        )
        .await
        .unwrap();
        apply(&db).await.unwrap();
        db.execute_unprepared("DELETE FROM site_events")
            .await
            .unwrap();
        history::recover(&db).await.unwrap();
        let runs = run::Entity::find().all(&db).await.unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].id, "recent");
        assert!(runs[0].ended_at.is_none());
        assert!(runs[0].interrupted_at.is_some());
    }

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
