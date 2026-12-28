use super::*;
use crate::{
    catalog::{self, categories},
    db::entity::{event, run, traffic},
    history,
};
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

#[tokio::test]
async fn event_upgrade_retries_and_preserves_the_original_service_and_operation() {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    Migrator::up(&db, Some(4)).await.unwrap();
    db.execute_unprepared(
        "INSERT INTO sites(id,name,root_path,entry,category_id,favorite_order,created_at,updated_at)
         VALUES ('a','旧站','demo','index.html','tools',0,1,1);
         INSERT INTO site_services VALUES ('a','main','static','.',5011,'file');
         INSERT INTO site_runs(id,site_id,started_at,port) VALUES ('r','a',1,5011);
         INSERT INTO site_events(run_id,service_key,operation_id,occurred_at,level,code)
         VALUES ('r','frontend','op',2,'info','READY');
         INSERT INTO site_daily_stats VALUES ('a','2026-12-28','group',3);
         CREATE TABLE next_events (conflict INTEGER)",
    ).await.unwrap();

    let schema = SchemaManager::new(&db);
    assert!(apply(&db).await.is_err());
    assert!(!schema.has_column("site_runs", "service_key").await.unwrap());
    assert!(
        schema
            .has_column("site_events", "service_key")
            .await
            .unwrap()
    );
    db.execute_unprepared("DROP TABLE next_events")
        .await
        .unwrap();
    apply(&db).await.unwrap();

    let site = catalog::get(&db, "a").await.unwrap();
    assert_eq!(site.category, "tools");
    assert_eq!(site.favorite_order, Some(0));
    assert_eq!(site.service.port, 5011);
    let log = history::recent(&db, "a", 10).await.unwrap();
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].service_key, "frontend");
    assert_eq!(log[0].operation_id.as_deref(), Some("op"));
    assert_eq!(log[0].time, 2);
    assert_eq!(
        traffic::Entity::find()
            .one(&db)
            .await
            .unwrap()
            .unwrap()
            .views,
        3
    );

    catalog::remove(&db, "a").await.unwrap();
    assert!(event::Entity::find().one(&db).await.unwrap().is_none());
    assert!(traffic::Entity::find().one(&db).await.unwrap().is_none());
}
