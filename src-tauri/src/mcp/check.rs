//! 仅在测试中运行官方 MCP 客户端，验证真实的本机 HTTP 调用。

use super::{ROUTE, Server};
use crate::project::ENTRY;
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
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].name, "inspect_project");

    let sample = tempfile::Builder::new()
        .prefix("唤页 测试 ")
        .tempdir()
        .unwrap();
    fs::write(sample.path().join(ENTRY), "<title>WakePage</title>").unwrap();
    let mut arguments = serde_json::Map::new();
    arguments.insert("path".into(), serde_json::json!(sample.path()));
    let request = CallToolRequestParams::new("inspect_project").with_arguments(arguments);
    let result = client.call_tool(request).await.unwrap();
    let data = result.structured_content.unwrap();
    assert_eq!(data["outcome"], "completed");
    assert_eq!(data["entry"], ENTRY);
    assert_eq!(data["name"], "WakePage");
    let _ = client.cancel().await;
}

/// 本机客户端无需令牌，网页来源受限，监听结束后可重新绑定同一端口。
#[tokio::test]
async fn serves_inspection_locally_and_releases_the_listener() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let url = format!("http://{address}{ROUTE}");
    let server = Server::start(listener).unwrap();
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
    drop(server._shutdown);
    server.task.await.unwrap().unwrap();
    TcpListener::bind(address).await.unwrap();
}
