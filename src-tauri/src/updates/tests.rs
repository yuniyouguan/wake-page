use super::*;
use axum::{Router, routing::get};
use serde_json::{Value, json};
use tauri::test::{mock_builder, mock_context, noop_assets};
use tokio::{net::TcpListener, time::timeout};
use tokio_util::sync::CancellationToken;

fn test_app() -> tauri::App<tauri::test::MockRuntime> {
    let config: Value = serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
    let mut ctx = mock_context(noop_assets());
    // Tauri 的模拟应用默认是 0.1.0，验包时需要比首个发行版更早的客户端。
    ctx.package_info_mut().version = semver::Version::new(0, 0, 0);
    let mut updater = config["plugins"]["updater"].clone();
    updater["dangerousInsecureTransportProtocol"] = true.into();
    ctx.config_mut().plugins.0.insert("updater".into(), updater);
    mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(ctx)
        .unwrap()
}

#[tokio::test]
async fn checks_overlap_and_the_first_valid_answer_cancels_the_other_request() {
    let app = test_app();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let feed = |path: &str| {
        app.updater_builder()
            .no_proxy()
            .endpoints(vec![format!("{base}/{path}").parse().unwrap()])
            .unwrap()
            .build()
            .unwrap()
    };
    let started = CancellationToken::new();
    let cancelled = CancellationToken::new();
    let slow_started = started.clone();
    let slow_cancelled = cancelled.clone();
    let latest = json!({"version":"0.1.0","url":format!("{base}/missing"),"signature":"same"});
    let router = Router::new()
        .route(
            "/slow",
            get(move || {
                slow_started.cancel();
                let guard = slow_cancelled.clone().drop_guard();
                async move {
                    let _guard = guard;
                    std::future::pending::<String>().await
                }
            }),
        )
        .route(
            "/fast",
            get(move || {
                let started = started.clone();
                let manifest = latest.to_string();
                async move {
                    started.cancelled().await;
                    manifest
                }
            }),
        )
        .route(
            "/current",
            get(|| async { axum::http::StatusCode::NO_CONTENT }),
        )
        .route("/invalid", get(|| async { "invalid" }))
        .route(
            "/different",
            get(|| async {
                r#"{"version":"0.1.0","url":"https://example.org/other","signature":"changed"}"#
            }),
        );
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    timeout(Duration::from_secs(5), async {
        let release = first_release(feed("slow"), feed("fast"))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(release.update.version, "0.1.0");
        cancelled.cancelled().await;
        assert!(
            first_release(feed("invalid"), feed("current"))
                .await
                .unwrap()
                .is_none()
        );
        assert!(matches!(
            first_release(feed("invalid"), feed("missing")).await,
            Err(Failure::Check)
        ));
        let changed = Release {
            update: release.update,
            backup: feed("different"),
        };
        assert_eq!(changed.package(|_| {}).await.unwrap_err(), Failure::Changed);
    })
    .await
    .unwrap();
    server.abort();
}

/// 用正式公钥、两个实际清单和签好的安装包验证发版产物，不启动安装程序。
#[test]
#[ignore = "requires signed release artifacts"]
fn verifies_signed_release() {
    let app = test_app();
    let updater = app.updater().unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../release")
        .join(version);
    for host in ["github", "gitee"] {
        let dir = root.join(host);
        let manifest = std::fs::read(dir.join("latest.json")).unwrap();
        let raw: Value = serde_json::from_slice(&manifest).unwrap();
        let update = updater.restore_update(raw.clone()).unwrap().unwrap();
        assert_eq!(update.version, version);
        assert_eq!(
            update.download_url.host_str().unwrap(),
            format!("{host}.com")
        );
        let filename = update
            .download_url
            .path_segments()
            .unwrap()
            .next_back()
            .unwrap();
        let mut bytes = std::fs::read(dir.join(filename)).unwrap();
        update.verify(&bytes).unwrap();
        let mut wrong_version = raw;
        wrong_version["version"] = "99.0.0".into();
        let wrong = updater.restore_update(wrong_version).unwrap().unwrap();
        assert!(wrong.verify(&bytes).is_err());
        bytes[0] ^= 1;
        assert!(update.verify(&bytes).is_err());
    }
}
