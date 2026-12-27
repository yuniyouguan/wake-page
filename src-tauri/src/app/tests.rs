//! 临时本机 HTTP + 真实数据库，不调用用户默认浏览器。

use super::*;
use crate::{
    error::{OPEN_FAILED, PORT_BUSY},
    project::ENTRY,
    runtime::Status,
};
use std::{fs, net::TcpListener};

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

/// 并发请求复用一个实例。范围、流量、打开失败和停止后的端口状态必须一致。
#[tokio::test]
async fn serves_only_the_selected_file_and_survives_a_browser_error() {
    let (_tmp, app, site) = fixture(true, |_| Err(OPEN_FAILED)).await;
    let id = &site.id;
    let (start, open) = tokio::join!(
        app.perform(id, Action::Start),
        app.perform(id, Action::Open)
    );
    assert_eq!(start.outcome, "completed", "{start:?}");
    assert_eq!(start.run_id, open.run_id);
    assert_eq!(open.error, Some(OPEN_FAILED));
    assert_eq!(open.status, Status::Running);
    assert!(app.get(id).await.unwrap().site.last_used.is_none());
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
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
    assert_eq!(app.perform(id, Action::Open).await.error, Some(PORT_BUSY));
    drop(occupied);
    let opened = app.perform(id, Action::Open).await;
    assert_eq!(opened.status, Status::Running, "{opened:?}");
    assert!(app.get(id).await.unwrap().site.last_used.is_some());
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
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
    history::clear_finished(&app.db, &live.id).await.unwrap();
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

/// 重启遇到未关闭的运行，不凭上次的端口或记录认定网站还在运行。
#[tokio::test]
async fn recovers_interrupted_history_without_inventing_live_instances() {
    let (tmp, app, site) = fixture(false, |_| Ok(())).await;
    let run = history::Run::new(&site.id, "test");
    run.begin(&app.db, site.port).await.unwrap();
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
    history::clear_finished(&app.db, id).await.unwrap();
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
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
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
