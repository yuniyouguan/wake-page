use super::*;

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
    assert!(
        start
            .url
            .as_deref()
            .is_some_and(|url| url.starts_with("http://localhost:"))
    );
    assert_eq!(start.run_id, open.run_id);
    assert_eq!(open.error, Some(OPEN_FAILED));
    assert_eq!(open.status, Status::Running);
    assert!(app.get(id).await.unwrap().site.last_used.is_none());
    let client = local_http();
    let url = format!("http://127.0.0.1:{}/", site.service.port);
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
    TcpListener::bind(("127.0.0.1", site.service.port)).unwrap();
    let daily = statistics::report(&app.db).await.unwrap();
    assert_eq!((daily[0].visitors, daily[0].views), (1, 2));
    let log = history::recent(&app.db, id, 50).await.unwrap();
    assert_eq!(log.iter().filter(|e| e.code == "READY").count(), 1);
    assert!(log.iter().any(|e| e.code == "OPEN_FAILED"));
    let retry = app.perform(id, Action::Start).await;
    assert_ne!(retry.run_id, start.run_id);
    assert_eq!(retry.status, Status::Running);
    app.shutdown().await;
    TcpListener::bind(("127.0.0.1", site.service.port)).unwrap();
}

/// 端口冲突不接管外部监听器，重试后历史仍可跨重启查询。
#[tokio::test]
async fn occupied_port_can_be_retried_and_directory_assets_are_scoped() {
    let (tmp, app, site) = fixture(false, |_| Ok(())).await;
    let id = &site.id;
    let occupied = TcpListener::bind(("127.0.0.1", site.service.port)).unwrap();
    let failed = app.perform(id, Action::Open).await;
    assert_eq!(failed.error, Some(PORT_BUSY));
    // 只改名称和分类，端口仍被占用，工作台应保留原故障和重试入口。
    app.update(Update {
        id: id.clone(),
        name: "改名".into(),
        category: "tools".into(),
        port: None,
        path: None,
        allow_lan: None,
        header_timeout_seconds: None,
        max_connections: None,
        max_connections_per_peer: None,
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
            .get(format!("http://127.0.0.1:{}/{suffix}", site.service.port))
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

/// 运行中切换局域网访问会短暂停止并恢复实例，同时更新监听范围。
#[tokio::test]
async fn lan_access_switches_the_listener_scope() {
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    let url = format!("http://127.0.0.1:{}/", site.service.port);
    let client = local_http();

    let first = app.perform(&site.id, Action::Start).await;
    assert_eq!(first.status, Status::Running);
    app.set_service_options(
        &site.id,
        catalog::ServiceOptionsPatch {
            allow_lan: true,
            header_timeout_seconds: Some(15),
            max_connections: Some(32),
            max_connections_per_peer: Some(8),
        },
    )
    .await
    .unwrap();
    assert!(app.get(&site.id).await.unwrap().site.service.allow_lan);
    let enabled = app.get(&site.id).await.unwrap();
    assert_eq!(enabled.live.status, Status::Running);
    let address = url::Url::parse(enabled.live.url.as_deref().unwrap()).unwrap();
    assert!(
        address
            .host_str()
            .unwrap()
            .parse::<std::net::Ipv4Addr>()
            .is_ok()
    );
    assert_eq!(enabled.site.service.header_timeout_seconds, 15);
    assert_eq!(enabled.site.service.max_connections, 32);
    assert_eq!(enabled.site.service.max_connections_per_peer, 8);
    assert_ne!(enabled.live.run_id, first.run_id);
    assert_eq!(
        client
            .get(&url)
            .header("Host", format!("192.168.1.20:{}", site.service.port))
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    app.set_service_options(
        &site.id,
        catalog::ServiceOptionsPatch {
            allow_lan: false,
            header_timeout_seconds: Some(15),
            max_connections: Some(32),
            max_connections_per_peer: Some(8),
        },
    )
    .await
    .unwrap();
    let disabled = app.get(&site.id).await.unwrap();
    assert_eq!(disabled.live.status, Status::Running);
    assert_ne!(disabled.live.run_id, enabled.live.run_id);
    assert_eq!(
        client
            .get(&url)
            .header("Host", format!("192.168.1.20:{}", site.service.port))
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    app.shutdown().await;
}

/// 并发提交部分网络配置时，每次都在网站锁内读取最新值，不覆盖另一请求刚写入的字段。
#[tokio::test]
async fn concurrent_service_option_patches_preserve_each_change() {
    let (_tmp, app, site) = fixture(true, |_| Ok(())).await;
    app.set_service_options(
        &site.id,
        catalog::ServiceOptionsPatch {
            allow_lan: false,
            header_timeout_seconds: Some(15),
            max_connections: Some(32),
            max_connections_per_peer: Some(8),
        },
    )
    .await
    .unwrap();

    let (timeout_update, connection_update) = tokio::join!(
        app.set_service_options(
            &site.id,
            catalog::ServiceOptionsPatch {
                allow_lan: false,
                header_timeout_seconds: Some(20),
                max_connections: None,
                max_connections_per_peer: None,
            },
        ),
        app.set_service_options(
            &site.id,
            catalog::ServiceOptionsPatch {
                allow_lan: false,
                header_timeout_seconds: None,
                max_connections: Some(128),
                max_connections_per_peer: None,
            },
        ),
    );
    timeout_update.unwrap();
    connection_update.unwrap();

    let service = app.get(&site.id).await.unwrap().site.service;
    assert_eq!(service.header_timeout_seconds, 20);
    assert_eq!(service.max_connections, 128);
    assert_eq!(service.max_connections_per_peer, 8);
    app.shutdown().await;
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
