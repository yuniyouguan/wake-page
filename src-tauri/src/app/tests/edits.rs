use super::*;

/// 已移除的网站收到迟到的命令时，读操作和操作复查都不能重建运行对象。
#[tokio::test]
async fn delayed_request_after_removal_does_not_restore_a_slot() {
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    app.remove(&site.id).await.unwrap();
    let op = app.perform(&site.id, Action::Open).await;
    assert_eq!(op.error, Some(crate::error::MISSING));
    assert_eq!(app.read_cover(&site.id).await, Err(crate::error::MISSING));
    assert!(app.slots.all().is_empty());
}

/// 收藏事务中途失败时保留旧顺序，既不通知刷新，也不影响仅订阅运行历史的面板。
#[tokio::test]
async fn only_committed_changes_notify_their_readers() {
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    let mut changes = app.changes.subscribe();
    app.save_favorites(vec![site.id.clone()]).await.unwrap();
    assert!(matches!(changes.try_recv(), Ok(Change::Sites)));
    assert!(app.save_favorites(vec!["removed".into()]).await.is_err());
    assert_eq!(
        app.get(&site.id).await.unwrap().site.favorite_order,
        Some(0)
    );
    app.clear_history(&site.id).await.unwrap();
    assert!(matches!(changes.try_recv(), Ok(Change::History)));
    assert!(changes.is_empty());
}

/// 源文件移动后允许重新定位。历史关联不丢失，启动后的展示信息可以单独修改。
#[tokio::test]
async fn relocated_site_keeps_identity_and_separates_history_from_active_run() {
    let (tmp, app, site) = fixture(false, |_| Ok(())).await;
    let id = &site.id;
    let moved = tmp.path().join("新位置");
    fs::rename(&site.folder, &moved).unwrap();
    let failed = app.perform(id, Action::Start).await;
    assert_eq!(failed.error.unwrap().code, "PROJECT_NOT_FOUND");
    let draft = |path| Update {
        id: id.clone(),
        name: "重命名".into(),
        category: "tools".into(),
        port: None,
        path,
        allow_lan: None,
        header_timeout_seconds: None,
        max_connections: None,
        max_connections_per_peer: None,
    };
    app.update(draft(Some(moved.clone()))).await.unwrap();
    let active = app.perform(id, Action::Start).await;
    assert_eq!(active.status, Status::Running);
    assert_eq!(app.update(draft(Some(moved.clone()))).await, Err(RUNNING));
    app.update(Update {
        name: "运行中改名".into(),
        ..draft(None)
    })
    .await
    .unwrap();
    let saved = app.get(id).await.unwrap();
    assert_eq!(saved.site.name, "运行中改名");
    assert_eq!(saved.site.service.port, site.service.port);
    assert_eq!(saved.live.run_id, active.run_id);
    app.clear_history(id).await.unwrap();
    let logs = history::recent(&app.db, id, 50).await.unwrap();
    assert_eq!(logs.len(), 2);
    assert!(
        logs.iter()
            .all(|event| Some(&event.run_id) == active.run_id.as_ref())
    );
    app.remove(id).await.unwrap();
    TcpListener::bind(("127.0.0.1", site.service.port)).unwrap();
    assert!(moved.join(ENTRY).is_file());
}

#[tokio::test]
async fn shutdown_finishes_accepted_edits_and_refuses_late_changes() {
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    let txn = app.db.begin().await.unwrap();
    let (save, (), released) = tokio::join!(
        biased;
        app.save_favorites(vec![site.id.clone()]),
        app.shutdown(),
        txn.rollback(),
    );
    released.unwrap();
    save.unwrap();
    assert_eq!(app.save_favorites(vec![]).await, Err(CANCELLED));
    assert_eq!(app.remove(&site.id).await, Err(CANCELLED));
    assert_eq!(app.control(&site.id, Action::Start).await, Err(CANCELLED));
    assert_eq!(
        app.get(&site.id).await.unwrap().site.favorite_order,
        Some(0)
    );
}
