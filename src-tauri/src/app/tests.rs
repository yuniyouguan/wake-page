//! 临时本机 HTTP + 真实数据库，不调用用户默认浏览器。

use super::*;
use crate::{
    catalog::{Import, Update},
    error::{CANCELLED, OPEN_FAILED, PORT_BUSY, RUNNING},
    project::ENTRY,
    runtime::Status,
};
use sea_orm::{ConnectionTrait, TransactionTrait};
use std::{fs, net::TcpListener, time::Duration};

/// 本机托管测试直连回环地址，不受系统代理设置影响。
fn local_http() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().build().unwrap()
}

/// 为每个测试建立独立站点，刻意在单文件旁放置无关文档。
async fn fixture(
    file: bool,
    browser: fn(&str) -> Result<()>,
) -> (tempfile::TempDir, Arc<Library>, Site) {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("中文 网站");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join(ENTRY), "<title>我的面板</title>").unwrap();
    fs::write(folder.join("style.css"), "body{}").unwrap();
    fs::write(folder.join(".env"), "private").unwrap();
    let path = if file { folder.join(ENTRY) } else { folder };
    let app = Library::load(tmp.path(), browser, None).await.unwrap();
    let site = app
        .import(Import {
            path,
            ..Default::default()
        })
        .await
        .unwrap()
        .site;
    (tmp, app, site)
}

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
    app.execute(&site.id, Action::Start, "start").await.unwrap();
    age_current_run(&app.db).await;
    app.execute(&site.id, Action::Stop, "stop").await.unwrap();
    let log = history::recent(&app.db, &site.id, 10).await.unwrap();
    assert_eq!(log.last().unwrap().code, "STOPPED");
}

/// 退出时让出唯一数据库连接之前，已成功送达的文档仍需计入当天统计。
#[tokio::test]
async fn shutdown_drains_visits_while_the_database_is_busy() {
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    app.execute(&site.id, Action::Start, "start").await.unwrap();
    let txn = app.db.begin().await.unwrap();
    let response = local_http()
        .get(format!("http://127.0.0.1:{}/", site.port))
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

/// 已有旧版分组的网站当天再次访问，浏览量递增，访客数不能因升级翻倍。
#[tokio::test]
async fn upgrade_preserves_todays_visitor_group() {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    let day = chrono::Local::now().date_naive().to_string();
    let mut old = DefaultHasher::new();
    (site.id.as_str(), &day, "Example/1.0").hash(&mut old);
    statistics::track(&app.db, &site.id, day, format!("{:016x}", old.finish()))
        .await
        .unwrap();
    app.execute(&site.id, Action::Start, "start").await.unwrap();
    let response = local_http()
        .get(format!("http://127.0.0.1:{}/", site.port))
        .header("user-agent", "Example/1.0")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    app.shutdown().await;
    let daily = statistics::report(&app.db).await.unwrap();
    assert_eq!((daily[0].visitors, daily[0].views), (1, 2));
}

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
    let open = tokio::spawn(async move { other.execute(&id, Action::Open, "open").await });
    tokio::time::timeout(Duration::from_secs(5), OPENING.notified())
        .await
        .unwrap();
    let restart = tokio::time::timeout(
        Duration::from_secs(3),
        app.execute(&site.id, Action::Restart, "restart"),
    )
    .await;
    FINISH.notify_one();
    let result = open.await.unwrap();
    restart.expect("重启不应等待系统浏览器").unwrap();
    assert_eq!(result, Err(CANCELLED));
    let current = app.get(&site.id).await.unwrap();
    assert_eq!(current.live.status, Status::Running);
    assert!(current.site.last_used.is_none());
    let log = history::recent(&app.db, &site.id, 10).await.unwrap();
    assert_eq!(log.last().unwrap().code, "READY");
    app.shutdown().await;
}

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

/// 并发请求复用一个实例。范围、流量、打开失败和停止后的端口状态必须一致。
#[tokio::test]
async fn serves_only_the_selected_file_and_survives_a_browser_error() {
    let (_tmp, app, site) = fixture(true, |_| Err(OPEN_FAILED)).await;
    let id = &site.id;
    let (start, open) = tokio::join!(
        app.perform(id, Action::Start),
        app.perform(id, Action::Open)
    );
    assert_eq!(start.outcome, operation::Outcome::Completed, "{start:?}");
    assert_eq!(start.run_id, open.run_id);
    assert_eq!(open.error, Some(OPEN_FAILED));
    assert_eq!(open.status, Status::Running);
    assert!(app.get(id).await.unwrap().site.last_used.is_none());
    let client = local_http();
    let url = format!("http://127.0.0.1:{}/", site.port);
    for _ in 0..2 {
        let response = client.get(&url).send().await.unwrap();
        assert_eq!(response.text().await.unwrap(), "<title>我的面板</title>");
    }
    assert_eq!(
        client
            .get(format!("{url}style.css"))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    assert_eq!(
        client
            .get(&url)
            .header("Host", "example.com")
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    assert_eq!(
        client
            .get(&url)
            .header("user-agent", statistics::COVER_AGENT)
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    assert_eq!(app.perform(id, Action::Stop).await.status, Status::Stopped);
    TcpListener::bind(("127.0.0.1", site.port)).unwrap();
    let daily = statistics::report(&app.db).await.unwrap();
    assert_eq!((daily[0].visitors, daily[0].views), (1, 2));
    let log = history::recent(&app.db, id, 50).await.unwrap();
    assert_eq!(log.iter().filter(|e| e.code == "READY").count(), 1);
    assert!(log.iter().any(|e| e.code == "OPEN_FAILED"));
    let retry = app.perform(id, Action::Start).await;
    assert_ne!(retry.run_id, start.run_id);
    assert_eq!(retry.status, Status::Running);
    app.shutdown().await;
    TcpListener::bind(("127.0.0.1", site.port)).unwrap();
}

/// 端口冲突不接管外部监听器，重试后历史仍可跨重启查询。
#[tokio::test]
async fn occupied_port_can_be_retried_and_directory_assets_are_scoped() {
    let (tmp, app, site) = fixture(false, |_| Ok(())).await;
    let id = &site.id;
    let occupied = TcpListener::bind(("127.0.0.1", site.port)).unwrap();
    let failed = app.perform(id, Action::Open).await;
    assert_eq!(failed.error, Some(PORT_BUSY));
    // 只改名称和分类，端口仍被占用，工作台应保留原故障和重试入口。
    app.update(Update {
        id: id.clone(),
        name: "改名".into(),
        category: "tools".into(),
        port: None,
        path: None,
    })
    .await
    .unwrap();
    let live = app.get(id).await.unwrap().live;
    assert_eq!(live.status, Status::Failed);
    assert_eq!(live.error, Some(PORT_BUSY));
    assert_eq!(live.run_id, failed.run_id);
    drop(occupied);
    let opened = app.perform(id, Action::Open).await;
    assert_eq!(opened.status, Status::Running, "{opened:?}");
    assert!(app.get(id).await.unwrap().site.last_used.is_some());
    let client = local_http();
    for (suffix, expected) in [
        ("style.css", 200),
        (".env", 404),
        ("%2e%2e%2fdata/wakepage.sqlite3", 404),
    ] {
        let response = client
            .get(format!("http://127.0.0.1:{}/{suffix}", site.port))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), expected, "{suffix}");
    }
    let retry = app.perform(id, Action::Restart).await;
    assert_eq!(retry.status, Status::Running);
    assert_ne!(opened.run_id, retry.run_id);
    app.shutdown().await;
    drop(app);
    let next = Library::load(tmp.path(), |_| Ok(()), None).await.unwrap();
    let entries = history::recent(&next.db, id, 50).await.unwrap();
    assert!(entries.iter().any(|e| e.code == "PORT_IN_USE"));
    assert_eq!(entries.last().unwrap().code, "SHUTDOWN");
    assert_eq!(next.get(id).await.unwrap().live.status, Status::Stopped);
    next.remove(id).await.unwrap();
    assert!(history::recent(&next.db, id, 50).await.unwrap().is_empty());
    assert!(PathBuf::from(&site.folder).join(ENTRY).exists());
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
        app.execute(&site.id, Action::Start, "start").await.unwrap();
    }
    app.execute(&stopped.id, Action::Stop, "stop")
        .await
        .unwrap();
    app.shutdown().await;
    app.clear_history(&live.id).await.unwrap();
    drop(app);

    let _occupied = TcpListener::bind(("127.0.0.1", blocked.port)).unwrap();
    let next = Library::load(tmp.path(), |_| panic!("不应打开浏览器"), None)
        .await
        .unwrap();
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

/// 重启遇到未关闭的运行，不凭上次的端口或记录认定网站还在运行。
#[tokio::test]
async fn recovers_interrupted_history_without_inventing_live_instances() {
    let (tmp, app, site) = fixture(false, |_| Ok(())).await;
    let run = history::Run::new(&site, "test");
    run.begin(&app.db).await.unwrap();
    age_current_run(&app.db).await;
    drop(app);
    let app = Library::load(tmp.path(), |_| Ok(()), None).await.unwrap();
    let log = history::recent(&app.db, &site.id, 50).await.unwrap();
    assert_eq!(log.last().unwrap().code, "INTERRUPTED");
    assert_eq!(
        app.get(&site.id).await.unwrap().live.status,
        Status::Stopped
    );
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
    assert_eq!(saved.site.port, site.port);
    assert_eq!(saved.live.run_id, active.run_id);
    app.clear_history(id).await.unwrap();
    let logs = history::recent(&app.db, id, 50).await.unwrap();
    assert_eq!(logs.len(), 2);
    assert!(
        logs.iter()
            .all(|event| Some(&event.run_id) == active.run_id.as_ref())
    );
    app.remove(id).await.unwrap();
    TcpListener::bind(("127.0.0.1", site.port)).unwrap();
    assert!(moved.join(ENTRY).is_file());
}

/// 目录内的自定义入口使用自身相对位置，配置文件不作为网页资源暴露。
#[tokio::test]
async fn manifest_preserves_the_base_url_of_a_nested_entry() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("项目");
    let nested = root.join("演示 #1%20");
    fs::create_dir_all(&nested).unwrap();
    fs::write(
        nested.join("home.html"),
        "<link rel='stylesheet' href='app.css'>",
    )
    .unwrap();
    fs::write(nested.join("app.css"), "body{}").unwrap();
    fs::write(
        root.join("wakepage.json"),
        r#"{"version":1,"name":"嵌套页面","entry":"演示 #1%20/home.html","runtime":{"type":"static"}}"#,
    ).unwrap();
    let app = Library::load(tmp.path(), |_| Ok(()), None).await.unwrap();
    let site = app
        .import(Import {
            path: root,
            ..Default::default()
        })
        .await
        .unwrap()
        .site;
    assert_eq!(site.name, "嵌套页面");
    let active = app.perform(&site.id, Action::Start).await;
    assert_eq!(active.status, Status::Running, "{active:?}");
    let url = url::Url::parse(active.url.as_deref().unwrap()).unwrap();
    let client = local_http();
    let css = client
        .get(url.join("app.css").unwrap())
        .send()
        .await
        .unwrap();
    assert_eq!(css.text().await.unwrap(), "body{}");
    assert_eq!(
        client
            .get(url.join("/wakepage.json").unwrap())
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    app.shutdown().await;
}
