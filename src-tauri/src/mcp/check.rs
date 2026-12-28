//! 仅在测试中运行官方 MCP 客户端，验证真实的本机 HTTP 调用。

use super::{Listener, McpState, ROUTE, Server};
use crate::{
    app::{Backend, Library},
    project::ENTRY,
};
use rmcp::{
    ServiceExt,
    model::CallToolRequestParams,
    transport::streamable_http_client::{
        StreamableHttpClientTransport, StreamableHttpClientTransportConfig,
    },
};
use std::{fs, time::Duration};
use tokio::{net::TcpListener, time::timeout};

/// 自检只使用临时文件，直连回环地址，不依赖系统代理或用户已有的配置。
async fn inspect_sample(http: reqwest::Client, url: String) {
    let transport = StreamableHttpClientTransport::with_client(
        http,
        StreamableHttpClientTransportConfig::with_uri(url),
    );
    let client = ().serve(transport).await.unwrap();
    let tools = client.list_all_tools().await.unwrap();
    assert!(tools.iter().any(|t| t.name == "inspect_project"));
    assert!(tools.iter().any(|t| t.name == "set_site_access"));

    let missing = CallToolRequestParams::new("get_site").with_arguments(
        serde_json::json!({"siteId":"site_missing"})
            .as_object()
            .unwrap()
            .clone(),
    );
    let failure = client.call_tool(missing).await.unwrap();
    assert_eq!(failure.is_error, Some(true));
    assert_eq!(
        failure.structured_content.unwrap()["error"]["code"],
        "SITE_NOT_FOUND"
    );

    let sample = tempfile::Builder::new()
        .prefix("唤页 测试 ")
        .tempdir()
        .unwrap();
    fs::write(sample.path().join(ENTRY), "<title>WakePage</title>").unwrap();
    let call = |tool: &'static str, args: serde_json::Value| {
        let request =
            CallToolRequestParams::new(tool).with_arguments(args.as_object().unwrap().clone());
        let client = &client;
        async move {
            client
                .call_tool(request)
                .await
                .unwrap()
                .structured_content
                .unwrap()
        }
    };
    let source = serde_json::json!({"path":sample.path()});
    let data = call("inspect_project", source.clone()).await;
    assert_eq!(data["outcome"], "completed");
    assert_eq!(data["entry"], ENTRY);
    assert_eq!(data["name"], "WakePage");
    let imported = call("import_site", source).await;
    assert_eq!(imported["created"], true);
    assert_eq!(imported["allowLan"], false);
    assert_eq!(imported["headerTimeoutSeconds"], 10);
    assert_eq!(imported["maxConnections"], 64);
    assert_eq!(imported["maxConnectionsPerPeer"], 16);
    let target = serde_json::json!({"siteId":imported["siteId"]});
    let access = call(
        "set_site_access",
        serde_json::json!({
            "siteId": imported["siteId"], "allowLan": true,
            "headerTimeoutSeconds": 15, "maxConnections": 32, "maxConnectionsPerPeer": 8
        }),
    )
    .await;
    assert_eq!(access["allowLan"], true);
    assert_eq!(access["headerTimeoutSeconds"], 15);
    assert_eq!(access["maxConnections"], 32);
    assert_eq!(access["maxConnectionsPerPeer"], 8);
    assert_eq!(access["status"], "stopped");
    let preserved = call(
        "set_site_access",
        serde_json::json!({"siteId": imported["siteId"], "allowLan": false}),
    )
    .await;
    assert_eq!(preserved["allowLan"], false);
    assert_eq!(preserved["headerTimeoutSeconds"], 15);
    assert_eq!(preserved["maxConnections"], 32);
    assert_eq!(preserved["maxConnectionsPerPeer"], 8);
    assert_eq!(
        call("list_sites", serde_json::json!({})).await["sites"][0]["siteId"],
        imported["siteId"]
    );
    let start = call("start_site", target.clone()).await;
    assert_eq!(start["status"], "running", "{start}");
    let opened = call("open_site", target.clone()).await;
    assert_eq!(start["runId"], opened["runId"]);
    let info = call(
        "get_site",
        serde_json::json!({"siteId":imported["siteId"],"operationId":opened["operationId"]}),
    )
    .await;
    assert_eq!(info["operation"]["outcome"], "completed");
    assert_eq!(call("stop_site", target.clone()).await["status"], "stopped");
    assert_eq!(
        call("get_logs", target).await["logs"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()["code"],
        "STOPPED"
    );
    let _ = client.cancel().await;
}

/// 本机客户端无需令牌，网页来源受限，监听结束后可重新绑定同一端口。
#[tokio::test]
async fn serves_static_project_tools_locally_and_releases_the_listener() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let url = format!("http://{address}{ROUTE}");
    let data = tempfile::tempdir().unwrap();
    let app = Library::load(data.path(), |_| Ok(()), None).await.unwrap();
    let server = Server::start(listener, Backend(Ok(app.clone()))).unwrap();
    let http = reqwest::Client::builder().no_proxy().build().unwrap();
    timeout(
        Duration::from_secs(8),
        inspect_sample(http.clone(), url.clone()),
    )
    .await
    .unwrap();

    let response = http
        .post(&url)
        .header("Origin", "https://example.org")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 403);
    let state = McpState {
        server: tokio::sync::Mutex::new(Listener::Running(server)),
        backend: Backend(Ok(app)),
    };
    state.shutdown().await;
    assert_eq!(state.ensure_running().await, Err("CANCELLED"));
    TcpListener::bind(address).await.unwrap();
}
