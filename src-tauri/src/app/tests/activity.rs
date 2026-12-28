use super::*;

/// 让测试库中唯一的运行跨过 30 天保留期，模拟长期驻留。
async fn age_current_run(db: &DatabaseConnection) {
    db.execute_unprepared(
        "UPDATE site_runs SET started_at = started_at - 31*86400000, ready_at = ready_at - 31*86400000;
         UPDATE site_events SET occurred_at = occurred_at - 31*86400000",
    ).await.unwrap();
}

/// 运行很久的站点刚停止时仍能查询其停止原因。
#[tokio::test]
async fn stopping_a_long_running_site_preserves_the_latest_event() {
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    app.control(&site.id, Action::Start).await.unwrap();
    age_current_run(&app.db).await;
    app.control(&site.id, Action::Stop).await.unwrap();
    let log = history::recent(&app.db, &site.id, 10).await.unwrap();
    assert_eq!(log.last().unwrap().code, "STOPPED");
}

/// 退出时让出唯一数据库连接之前，已成功送达的文档仍需计入当天统计。
#[tokio::test]
async fn shutdown_drains_visits_while_the_database_is_busy() {
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    app.control(&site.id, Action::Start).await.unwrap();
    let txn = app.db.begin().await.unwrap();
    let response = local_http()
        .get(format!("http://127.0.0.1:{}/", site.service.port))
        .header("connection", "close")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.text().await.unwrap(), "<title>我的面板</title>");
    tokio::join!(app.shutdown(), async {
        tokio::time::sleep(Duration::from_millis(2800)).await;
        txn.rollback().await.unwrap();
    });
    let rows = statistics::report(&app.db).await.unwrap();
    assert_eq!(rows.iter().map(|row| row.views).sum::<i64>(), 1);
}

/// 重启遇到未关闭的运行，不凭上次的端口或记录认定网站还在运行。
#[tokio::test]
async fn recovers_interrupted_history_without_inventing_live_instances() {
    let (tmp, app, mut site) = fixture(false, |_| Ok(())).await;
    site.service.key = "frontend".into();
    let run = history::Run::new("run_test".into(), &site, "test");
    run.begin(&app.db).await.unwrap();
    age_current_run(&app.db).await;
    drop(app);
    let app = Library::load(tmp.path(), |_| Ok(()), None).await.unwrap();
    let log = history::recent(&app.db, &site.id, 50).await.unwrap();
    assert_eq!(log.last().unwrap().code, "INTERRUPTED");
    assert_eq!(log.last().unwrap().service_key, "frontend");
    assert_eq!(
        app.get(&site.id).await.unwrap().live.status,
        Status::Stopped
    );
}

#[tokio::test]
async fn active_history_is_bounded_before_stop() {
    use db::entity::event;
    use sea_orm::{ActiveValue::Set, EntityTrait, PaginatorTrait};
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    let run = history::Run::new("run_test".into(), &site, "first");
    run.begin(&app.db).await.unwrap();
    // 一次填到边界，避免数百次独立的磁盘提交干扰同一台机器上的并发测试。
    event::Entity::insert_many((0..499).map(|index| event::ActiveModel {
        site_id: Set(site.id.clone()),
        run_id: Set(run.id.clone()),
        operation_id: Set(Some(index.to_string())),
        occurred_at: Set(index),
        level: Set("info".into()),
        code: Set("OPENED".into()),
        ..Default::default()
    }))
    .exec_without_returning(&app.db)
    .await
    .unwrap();
    for index in 499..=500 {
        run.event(
            &app.db,
            Some(&index.to_string()),
            history::Event::Browser(Ok(())),
        )
        .await
        .unwrap();
    }
    let count = event::Entity::find().count(&app.db).await.unwrap();
    assert_eq!(count, 500);
    let log = history::recent(&app.db, &site.id, 500).await.unwrap();
    assert_eq!(log[0].operation_id.as_deref(), Some("1"));
    assert_eq!(log.last().unwrap().operation_id.as_deref(), Some("500"));
}

#[tokio::test]
async fn pending_page_views_are_merged_and_drained_across_batches() {
    use axum::http::{HeaderMap, HeaderValue, Method, header::USER_AGENT};
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    let (tx, pending) = mpsc::channel(512);
    let mut headers = HeaderMap::new();
    for i in 0..300 {
        let agent = if i % 2 == 0 { "Browser/1" } else { "Browser/2" };
        headers.insert(USER_AGENT, HeaderValue::from_static(agent));
        tx.try_send(statistics::visit(&Method::GET, &headers, &site.id).unwrap())
            .unwrap();
    }
    drop(tx);
    let mut updates = app.changes.subscribe();
    statistics::record(app.db.clone(), site.id, pending, app.changes.clone()).await;
    let daily = statistics::report(&app.db).await.unwrap();
    assert_eq!((daily[0].visitors, daily[0].views), (2, 300));
    assert!(matches!(updates.try_recv(), Ok(Change::Traffic)));
    assert!(updates.len() < 300);
}

/// 局域网访客摘要有站点和日期级上限，避免变化的客户端标识耗尽磁盘。
#[tokio::test]
async fn daily_visitor_rows_are_bounded() {
    use crate::db::entity::traffic;
    use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    let day = chrono::Local::now().date_naive().to_string();
    app.db
        .execute_unprepared(&format!(
            "WITH RECURSIVE visitors(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM visitors WHERE n < 10001)
             INSERT INTO site_daily_stats(site_id, day, visitor, views)
             SELECT '{}', '{}', printf('visitor-%05d', n), 1 FROM visitors",
            site.id, day
        ))
        .await
        .unwrap();
    let rows = traffic::Entity::find()
        .filter(traffic::Column::SiteId.eq(site.id))
        .filter(traffic::Column::Day.eq(day))
        .all(&app.db)
        .await
        .unwrap();
    assert_eq!(rows.len(), 10_000);
    assert_eq!(rows.iter().map(|row| row.views).sum::<i64>(), 10_000);
    app.shutdown().await;
}
