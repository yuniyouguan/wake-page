//! Streamable HTTP 工具参数。网站导入复用业务输入，不另写字段映射。

use schemars::JsonSchema;
use serde::Deserialize;
use std::path::PathBuf;

/// 只读检查不会登记或执行脚本。
#[derive(Deserialize, JsonSchema)]
pub struct InspectRequest {
    /// 本机静态网站的绝对目录或 HTML 文件。
    pub path: PathBuf,
    /// 项目内的相对入口。
    pub entry: Option<String>,
}

/// 按名称、地址或端口匹配已登记的网站。
#[derive(Deserialize, JsonSchema)]
pub struct Search {
    /// 留空列出全部。
    pub query: Option<String>,
}

/// 针对网站的幂等控制请求。
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    /// 由导入或查询返回的网站标识。
    pub site_id: String,
}

/// 修改网站的网络监听配置。
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Access {
    /// 由导入或查询返回的网站标识。
    pub site_id: String,
    /// 开启后绑定 0.0.0.0，关闭后仅绑定 127.0.0.1。
    pub allow_lan: bool,
    /// 请求头读取超时，单位为秒。省略时保留当前值。
    pub header_timeout_seconds: Option<u32>,
    /// 允许的总连接数。省略时保留当前值。
    pub max_connections: Option<u32>,
    /// 允许的单 IP 连接数。省略时保留当前值。
    pub max_connections_per_peer: Option<u32>,
}

/// 单个网站和指定操作的最新快照。
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    /// 目标网站标识。
    pub site_id: String,
    /// 可选的待查询操作 ID。
    pub operation_id: Option<String>,
}

/// 只读取目标网站的事件，禁止从此入口读取应用日志和任意文件。
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Logs {
    /// 目标网站标识。
    pub site_id: String,
    /// 默认 50 条，最多 500 条。
    pub limit: Option<u64>,
}
