//! 只向本机 Agent 发布已实现的静态网站检测工具。

use crate::project::{self, ENTRY};
use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, Implementation, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router,
};
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;

/// 由 SDK 生成 MCP 工具参数说明。
#[derive(Deserialize, schemars::JsonSchema)]
struct InspectRequest {
    /// 本机静态网站的绝对目录，或其中 index.html 的绝对路径。
    path: PathBuf,
}

/// 当前应用版本的 MCP 工具集合。
#[derive(Clone)]
pub struct WakePage;

#[tool_router]
impl WakePage {
    /// 只读检查本机 index.html，返回建议名称和入口，不导入网站、不运行脚本。
    #[tool(annotations(
        read_only_hint = true,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn inspect_project(
        &self,
        Parameters(input): Parameters<InspectRequest>,
    ) -> CallToolResult {
        match project::inspect_project(input.path).await {
            Ok(site) => CallToolResult::structured(json!({
                "outcome": "completed",
                "root": site.root,
                "name": site.name,
                "entry": ENTRY,
                "runtime": { "type": "static" },
                "candidates": [ENTRY],
                "issues": [],
            })),
            Err(error) => CallToolResult::structured_error(json!({
                "outcome": "failed", "error": error,
            })),
        }
    }
}

#[tool_handler]
impl ServerHandler for WakePage {
    /// 仅声明工具能力，使客户端可识别服务来源与版本。
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("wakepage", env!("CARGO_PKG_VERSION")))
    }
}
