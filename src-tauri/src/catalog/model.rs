//! 桌面端和 MCP 使用同一份输入规则，不把数据库实体暴露给调用方。

use crate::{
    db::entity::{category, service, site},
    error::{Issue, Result},
    project::Scope,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 静态服务连接保护的默认值，导入和设置页共用同一套约定。
pub const DEFAULT_HEADER_TIMEOUT_SECONDS: u32 = 10;
pub const DEFAULT_MAX_CONNECTIONS: u32 = 64;
pub const DEFAULT_MAX_CONNECTIONS_PER_PEER: u32 = 16;

/// 选择时的原始路径用于保留授权，不能以识别后的目录代替单文件。
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Import {
    /// HTML 文件或项目目录的本机绝对路径。
    pub path: PathBuf,
    /// 项目相对入口，默认 index.html。
    pub entry: Option<String>,
    /// 用户指定的名称。
    pub name: Option<String>,
    /// 分类 ID，other 表示未分类。
    pub category: Option<String>,
    /// 可选的首选端口，冲突时不覆盖原登记。
    pub port: Option<u16>,
    /// 当前只支持 browser。
    pub open_mode: Option<String>,
    /// 是否把静态服务绑定到所有 IPv4 网卡，默认仅回环地址。
    pub allow_lan: Option<bool>,
    /// 请求头读取超时，单位为秒。
    pub header_timeout_seconds: Option<u32>,
    /// 允许的总连接数。
    pub max_connections: Option<u32>,
    /// 允许的单 IP 连接数。
    pub max_connections_per_peer: Option<u32>,
}

/// 编辑时只提交用户能修改的字段，保留历史和收藏顺序。
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    /// 网站 ID。
    pub id: String,
    /// 用户填写的名称。
    pub name: String,
    /// 分类 ID 或 other。
    pub category: String,
    /// 仅在用户明确更改端口时传入。
    pub port: Option<u16>,
    /// 重新定位时传入新的原始路径。
    pub path: Option<PathBuf>,
    /// 是否允许局域网访问。运行中由访问配置流程负责重启服务。
    pub allow_lan: Option<bool>,
    /// 请求头读取超时，单位为秒。
    pub header_timeout_seconds: Option<u32>,
    /// 允许的总连接数。
    pub max_connections: Option<u32>,
    /// 允许的单 IP 连接数。
    pub max_connections_per_peer: Option<u32>,
}

/// 运行中的静态服务网络配置，桌面端和 MCP 共用。
#[derive(Clone, Copy, Debug, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ServiceOptions {
    pub allow_lan: bool,
    pub header_timeout_seconds: u32,
    pub max_connections: u32,
    pub max_connections_per_peer: u32,
}

/// 监听配置的部分更新。省略的数值由应用层在网站锁内解析为当前值。
#[derive(Clone, Copy, Debug, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ServiceOptionsPatch {
    pub allow_lan: bool,
    pub header_timeout_seconds: Option<u32>,
    pub max_connections: Option<u32>,
    pub max_connections_per_peer: Option<u32>,
}

impl ServiceOptions {
    /// 连接保护值必须有明确上限，避免设置页或 MCP 意外放大资源占用。
    pub fn validate(&self) -> Result<()> {
        if !(1..=300).contains(&self.header_timeout_seconds)
            || !(1..=1024).contains(&self.max_connections)
            || !(1..=64).contains(&self.max_connections_per_peer)
            || self.max_connections_per_peer > self.max_connections
        {
            return Err(Issue::new(
                "INVALID_SERVICE_LIMITS",
                "请求头超时需为 1-300 秒，总连接数需为 1-1024，单 IP 连接数需为 1-64 且不能超过总连接数。",
            ));
        }
        Ok(())
    }
}

/// 单次导入结果可用于区分复用已有记录和新建记录。
#[derive(Debug, Serialize)]
pub struct ImportResult {
    /// 实际保存的站点信息。
    pub site: Site,
    /// 仅在本次新建时为真。
    pub created: bool,
}

/// 端口和授权范围属于服务。网站本身保留名称、分类和入口等信息。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Service {
    pub key: String,
    pub driver: String,
    pub port: u16,
    pub scope: Scope,
    /// 是否绑定 0.0.0.0，默认仅绑定 127.0.0.1。
    pub allow_lan: bool,
    pub header_timeout_seconds: u32,
    pub max_connections: u32,
    pub max_connections_per_peer: u32,
}

/// 供主界面展示的网站配置摘要，不包含高频日志和句柄。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Site {
    /// 以 ID 保持与运行时和历史的关联。
    pub id: String,
    /// 用户可重命名的网站名称。
    pub name: String,
    /// 项目规范目录。
    pub folder: String,
    /// 规范化后的相对入口。
    pub entry: String,
    /// 未归类的记录使用 other。
    pub category: String,
    /// 当前项目对外提供访问的服务。
    pub service: Service,
    /// 当前仅支持默认浏览器。
    pub open_mode: String,
    /// 收藏在快速启动中的位置。
    pub favorite_order: Option<i32>,
    /// 上次实际打开的时间。
    pub last_used: Option<i64>,
    /// 用于稳定排序的登记时间。
    pub created_at: i64,
}

impl Site {
    /// 业务层组合网站和主服务，避免每个界面独立拼装。
    pub(super) fn from_models(row: site::Model, main: service::Model) -> Result<Self> {
        let scope = match main.serve_scope.as_str() {
            "file" => Scope::File,
            "directory" => Scope::Directory,
            _ => {
                return Err(Issue::database(
                    "读取服务范围",
                    sea_orm::DbErr::Type("serve_scope".into()),
                ));
            }
        };
        let options = ServiceOptions {
            allow_lan: main.allow_lan,
            header_timeout_seconds: u32::try_from(main.header_timeout_seconds).map_err(|_| {
                Issue::database(
                    "读取请求头超时",
                    sea_orm::DbErr::Type("header_timeout_seconds".into()),
                )
            })?,
            max_connections: u32::try_from(main.max_connections).map_err(|_| {
                Issue::database(
                    "读取总连接数",
                    sea_orm::DbErr::Type("max_connections".into()),
                )
            })?,
            max_connections_per_peer: u32::try_from(main.max_connections_per_peer).map_err(
                |_| {
                    Issue::database(
                        "读取单 IP 连接数",
                        sea_orm::DbErr::Type("max_connections_per_peer".into()),
                    )
                },
            )?,
        };
        options.validate()?;
        Ok(Self {
            id: row.id,
            name: row.name,
            folder: row.root_path,
            entry: row.entry,
            category: row.category_id.unwrap_or_else(|| "other".into()),
            service: Service {
                key: main.service_key,
                driver: main.driver,
                port: main.port,
                scope,
                allow_lan: options.allow_lan,
                header_timeout_seconds: options.header_timeout_seconds,
                max_connections: options.max_connections,
                max_connections_per_peer: options.max_connections_per_peer,
            },
            open_mode: row.open_mode,
            favorite_order: row.favorite_order,
            last_used: row.last_opened_at,
            created_at: row.created_at,
        })
    }

    /// 由运行时和显示层共用固定本机地址，保留嵌套入口的相对资源基准。
    pub fn url(&self) -> String {
        let mut url = format!("http://localhost:{}/", self.service.port);
        if self.entry.contains('/') {
            let mut nested = url::Url::parse(&url).expect("本地 HTTP 地址");
            // 入口是磁盘文件名。逐段编码可区分文件名中的 %20 和实际空格。
            nested
                .path_segments_mut()
                .expect("HTTP 路径")
                .extend(self.entry.split('/'));
            url = nested.to_string();
        }
        url
    }
}

/// 分类选择器和排序界面共用的数据。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    /// 内置分类可直接使用 tools、life、design。
    pub id: String,
    /// 默认翻译键。
    pub builtin_key: Option<String>,
    /// 自定义名称原样显示。
    pub name: Option<String>,
    /// 颜色标识。
    pub color: String,
    /// 图标标识。
    pub icon: String,
}

impl From<category::Model> for Category {
    fn from(row: category::Model) -> Self {
        Self {
            id: row.id,
            builtin_key: row.builtin_key,
            name: row.name,
            icon: row.icon,
            color: row.color,
        }
    }
}

/// 编辑分类时使用的少量外观配置。
#[derive(Deserialize)]
pub struct CategoryDraft {
    /// 新建时留空。
    pub id: Option<String>,
    /// 用户指定的分类名称。
    pub name: String,
    /// 主题预设图标标识。
    pub icon: String,
    /// 主题预设颜色标识。
    pub color: String,
}
