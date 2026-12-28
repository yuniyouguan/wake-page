use super::*;

/// 系统尚未返回打开结果时允许重启，迟到的回调不应更新新实例或最近使用记录。
#[tokio::test]
async fn late_browser_result_does_not_block_or_update_a_restart() {
    use tokio::sync::Notify;
    /// 确认系统回调已经开始，避免依赖定时猜测。
    static OPENING: Notify = Notify::const_new();
    /// 重启完成后放行原请求。
    static FINISH: Notify = Notify::const_new();
    let (_tmp, app, site) = fixture(true, |_| {
        OPENING.notify_one();
        tokio::runtime::Handle::current().block_on(FINISH.notified());
        Ok(())
    })
    .await;
    let other = app.clone();
    let id = site.id.clone();
    let open = tokio::spawn(async move { other.perform(&id, Action::Open).await });
    tokio::time::timeout(Duration::from_secs(5), OPENING.notified())
        .await
        .unwrap();
    let original = app.get(&site.id).await.unwrap().live.run_id.unwrap();
    let restart = tokio::time::timeout(
        Duration::from_secs(3),
        app.control(&site.id, Action::Restart),
    )
    .await;
    FINISH.notify_one();
    let result = open.await.unwrap();
    restart.expect("重启不应等待系统浏览器").unwrap();
    assert_eq!(result.error, Some(CANCELLED));
    assert_eq!(result.run_id.as_ref(), Some(&original));
    assert!(result.url.is_none());
    let lookup = app.operation(&site.id, &result.operation_id).unwrap();
    assert_eq!(lookup.run_id, result.run_id);
    let current = app.get(&site.id).await.unwrap();
    assert_eq!(current.live.status, Status::Running);
    assert!(current.site.last_used.is_none());
    let log = history::recent(&app.db, &site.id, 10).await.unwrap();
    assert_eq!(log.last().unwrap().code, "READY");
    app.shutdown().await;
}

/// 登录时只恢复退出前仍在运行的网站，单个端口冲突不妨碍其他站点。
#[tokio::test]
async fn login_restores_only_ready_sites_without_opening_a_browser() {
    let (tmp, app, live) = fixture(false, |_| Ok(())).await;
    let add = async |name: &str| {
        let path = tmp.path().join(format!("{name}.html"));
        fs::write(&path, name).unwrap();
        let input = Import {
            path,
            ..Default::default()
        };
        app.import(input).await.unwrap().site
    };
    let stopped = add("已手动停止").await;
    let blocked = add("端口被占用").await;
    for site in [&live, &stopped, &blocked] {
        app.control(&site.id, Action::Start).await.unwrap();
    }
    app.control(&stopped.id, Action::Stop).await.unwrap();
    app.shutdown().await;
    drop(app);

    let _occupied = TcpListener::bind(("127.0.0.1", blocked.service.port)).unwrap();
    let next = Library::load(tmp.path(), |_| panic!("不应打开浏览器"), None)
        .await
        .unwrap();
    // 清除上一轮运行记录不应改变独立保存的登录恢复名单。
    next.clear_history(&live.id).await.unwrap();
    let mut events = next.changes.subscribe();
    next.begin_session(true).await;
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        while next.get(&live.id).await.unwrap().live.status != Status::Running
            || next.get(&blocked.id).await.unwrap().live.status != Status::Failed
        {
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    assert_eq!(
        next.get(&blocked.id).await.unwrap().live.error,
        Some(PORT_BUSY)
    );
    assert_eq!(
        next.get(&stopped.id).await.unwrap().live.status,
        Status::Stopped
    );
    assert!(next.get(&live.id).await.unwrap().site.last_used.is_none());
    let log = history::recent(&next.db, &live.id, 50).await.unwrap();
    assert_eq!(log.last().unwrap().code, "READY");
    next.shutdown().await;
    drop(next);

    let manual = Library::load(tmp.path(), |_| Ok(()), None).await.unwrap();
    manual.begin_session(false).await;
    assert_eq!(
        manual.get(&live.id).await.unwrap().live.status,
        Status::Stopped
    );
}

/// 意外失去监听器后回收本次运行，记录失败并允许在原端口重试。
#[tokio::test]
async fn unexpected_exit_records_failure_and_releases_the_instance() {
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    let start = app.perform(&site.id, Action::Start).await;
    assert_eq!(start.status, Status::Running);
    let slot = app.slots.slot(&site.id).unwrap();
    let mut changes = app.changes.subscribe();
    slot.instance
        .lock()
        .await
        .as_ref()
        .unwrap()
        .server
        .interrupt_listener();
    tokio::time::timeout(Duration::from_secs(4), async {
        while slot.snapshot().status != Status::Failed {
            changes.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    let events = history::recent(&app.db, &site.id, 5).await.unwrap();
    let last = events.last().unwrap();
    assert_eq!(last.code, "SERVICE_EXITED");
    assert_eq!(Some(&last.run_id), start.run_id.as_ref());
    let retry = app.perform(&site.id, Action::Start).await;
    assert_eq!(retry.status, Status::Running);
    assert_ne!(retry.run_id, start.run_id);
    app.shutdown().await;
}

/// 配置查询等待数据库连接时，用户已经可以取消，不能在连接释放后再打开浏览器。
#[tokio::test]
async fn stop_cancels_a_launch_queued_on_the_database() {
    let (_tmp, app, site) = fixture(true, |_| Err(OPEN_FAILED)).await;
    let txn = app.db.begin().await.unwrap();
    let (opening, stopping, released) = tokio::join!(
        biased;
        app.control(&site.id, Action::Open),
        app.control(&site.id, Action::Stop),
        txn.rollback(),
    );
    released.unwrap();
    stopping.unwrap();
    assert_eq!(opening, Err(CANCELLED));
    let log = history::recent(&app.db, &site.id, 10).await.unwrap();
    assert_eq!(log.last().unwrap().code, "CANCELLED");
    assert!(!log.iter().any(|event| event.code == "READY"));
    assert_eq!(app.slots.snapshot(&site.id).status, Status::Stopped);
    TcpListener::bind(("127.0.0.1", site.service.port)).unwrap();
}
