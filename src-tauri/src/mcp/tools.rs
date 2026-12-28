//! MCP 只负责协议转换，导入、运行和数据读取走和桌面一致的业务入口。

use super::requests::*;
use crate::{
    app::{Action, Backend},
    catalog::{self, Import, ServiceOptions},
    error::{Issue, Result as AppResult},
    history, project,
};
use rmcp::{
    ServerHandler,
    handler::server::{tool::IntoCallToolResult, wrapper::Parameters},
    model::{CallToolResponse, CallToolResult, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};
use serde_json::json;

/// 各工具直接用 ? 传播业务错误，交给 rmcp 设置 isError 并保留结构化的恢复建议。
impl IntoCallToolResult for Issue {
    fn into_call_tool_result(self) -> Result<CallToolResponse, rmcp::ErrorData> {
        CallToolResult::structured_error(json!({"outcome": "failed", "error": self}))
            .into_call_tool_result()
    }
}

/// 每个客户端共用同一应用实例。
#[derive(Clone)]
pub struct WakePage(pub Backend);

impl WakePage {
    /// 统一返回运行结果和操作进度。
    async fn control(&self, site_id: &str, action: Action) -> AppResult<CallToolResult> {
        let result = self.0.library()?.perform(site_id, action).await;
        let value = json!(result);
        // 打开浏览器失败时仍然返回可访问的地址和运行 ID。
        Ok(if result.error.is_some() {
            CallToolResult::structured_error(value)
        } else {
            CallToolResult::structured(value)
        })
    }
}

#[tool_router]
impl WakePage {
    /// 只读检查本机静态 HTML，返回规范目录、选中范围、建议名称及入口。不会导入或运行项目。
    #[tool(annotations(
        read_only_hint = true,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn inspect_project(
        &self,
        Parameters(input): Parameters<InspectRequest>,
    ) -> AppResult<CallToolResult> {
        let project = project::inspect(input.path, input.entry).await?;
        Ok(CallToolResult::structured(json!({
            "outcome": "completed",
            "root": project.root, "name": project.name, "entry": project.entry,
            "scope": project.scope, "category": project.category, "openMode": project.open_mode,
            "runtime": { "type": project.driver }, "candidates": [project.entry], "issues": []
        })))
    }

    /// 将用户选择的静态文件或目录加入网站库。重复导入不覆盖已有配置，不启动服务。
    #[tool(annotations(
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    async fn import_site(
        &self,
        Parameters(input): Parameters<Import>,
    ) -> AppResult<CallToolResult> {
        let app = self.0.library()?;
        let saved = app.import(input).await?;
        let info = app.summary(saved.site);
        Ok(CallToolResult::structured(json!({
            "outcome": "completed", "siteId": info.site.id, "created": saved.created,
            "name": info.site.name, "port": info.site.service.port, "status": info.live.status,
            "scope": info.site.service.scope, "allowLan": info.site.service.allow_lan,
            "headerTimeoutSeconds": info.site.service.header_timeout_seconds,
            "maxConnections": info.site.service.max_connections,
            "maxConnectionsPerPeer": info.site.service.max_connections_per_peer
        })))
    }

    /// 按名称或端口列出网站摘要和可供指定的分类 ID。
    #[tool(annotations(
        read_only_hint = true,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn list_sites(&self, Parameters(input): Parameters<Search>) -> AppResult<CallToolResult> {
        let app = self.0.library()?;
        let query = input.query.unwrap_or_default().trim().to_lowercase();
        let snapshot = app.snapshot().await?;
        let sites = snapshot.sites.into_iter()
            .filter(|s| s.site.name.to_lowercase().contains(&query) || s.site.url().contains(&query))
            .map(|s| json!({
                "siteId": s.site.id, "name": s.site.name, "root": s.site.folder, "entry": s.site.entry,
                "port": s.site.service.port, "status": s.live.status, "category": s.site.category,
                "allowLan": s.site.service.allow_lan,
                "headerTimeoutSeconds": s.site.service.header_timeout_seconds,
                "maxConnections": s.site.service.max_connections,
                "maxConnectionsPerPeer": s.site.service.max_connections_per_peer,
                "url": s.live.url
            })).collect::<Vec<_>>();
        Ok(CallToolResult::structured(json!({
            "outcome": "completed", "sites": sites, "categories": snapshot.categories
        })))
    }

    /// 查看网站配置、当前状态或一次已提交操作的结果，不重复执行操作。
    #[tool(annotations(
        read_only_hint = true,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn get_site(&self, Parameters(input): Parameters<Detail>) -> AppResult<CallToolResult> {
        let app = self.0.library()?;
        let item = app.get(&input.site_id).await?;
        let operation = input
            .operation_id
            .as_deref()
            .map(|op| app.operation(&input.site_id, op))
            .transpose()?;
        Ok(CallToolResult::structured(json!({
            "outcome": "completed", "siteId": item.site.id, "name": item.site.name,
            "root": item.site.folder, "entry": item.site.entry, "category": item.site.category,
            "scope": item.site.service.scope, "port": item.site.service.port, "runtime": { "type": item.site.service.driver },
            "openMode": item.site.open_mode, "status": item.live.status, "runId": item.live.run_id,
            "allowLan": item.site.service.allow_lan,
            "headerTimeoutSeconds": item.site.service.header_timeout_seconds,
            "maxConnections": item.site.service.max_connections,
            "maxConnectionsPerPeer": item.site.service.max_connections_per_peer,
            "url": item.live.url, "error": item.live.error,
            "operation": operation
        })))
    }

    /// 设置网站网络监听配置。运行中的网站会短暂停止并按新配置恢复。
    #[tool(annotations(
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    async fn set_site_access(
        &self,
        Parameters(input): Parameters<Access>,
    ) -> AppResult<CallToolResult> {
        let app = self.0.library()?;
        let item = app.get(&input.site_id).await?;
        app.set_service_options(
            &input.site_id,
            ServiceOptions {
                allow_lan: input.allow_lan,
                header_timeout_seconds: input
                    .header_timeout_seconds
                    .unwrap_or(item.site.service.header_timeout_seconds),
                max_connections: input
                    .max_connections
                    .unwrap_or(item.site.service.max_connections),
                max_connections_per_peer: input
                    .max_connections_per_peer
                    .unwrap_or(item.site.service.max_connections_per_peer),
            },
        )
        .await?;
        let item = app.get(&input.site_id).await?;
        Ok(CallToolResult::structured(json!({
            "outcome": "completed", "siteId": item.site.id,
            "allowLan": item.site.service.allow_lan,
            "headerTimeoutSeconds": item.site.service.header_timeout_seconds,
            "maxConnections": item.site.service.max_connections,
            "maxConnectionsPerPeer": item.site.service.max_connections_per_peer,
            "status": item.live.status, "url": item.live.url
        })))
    }

    /// 在本机启动或复用网站服务，不打开浏览器。
    #[tool(annotations(
        destructive_hint = false,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    async fn start_site(&self, Parameters(input): Parameters<Target>) -> AppResult<CallToolResult> {
        self.control(&input.site_id, Action::Start).await
    }

    /// 按用户请求启动或复用服务，并用系统默认浏览器打开网页。
    #[tool(annotations(destructive_hint = false, open_world_hint = true))]
    async fn open_site(&self, Parameters(input): Parameters<Target>) -> AppResult<CallToolResult> {
        self.control(&input.site_id, Action::Open).await
    }

    /// 停止唤页托管的网站或取消准备，不结束外部进程。
    #[tool(annotations(idempotent_hint = true, open_world_hint = false))]
    async fn stop_site(&self, Parameters(input): Parameters<Target>) -> AppResult<CallToolResult> {
        self.control(&input.site_id, Action::Stop).await
    }

    /// 查看指定网站最近的脱敏运行事件，默认 50 条。
    #[tool(annotations(
        read_only_hint = true,
        destructive_hint = false,
        open_world_hint = false
    ))]
    async fn get_logs(&self, Parameters(input): Parameters<Logs>) -> AppResult<CallToolResult> {
        let app = self.0.library()?;
        catalog::get(&app.db, &input.site_id).await?;
        let logs = history::recent(&app.db, &input.site_id, input.limit.unwrap_or(50)).await?;
        Ok(CallToolResult::structured(json!({
            "outcome": "completed", "siteId": input.site_id, "logs": logs
        })))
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
