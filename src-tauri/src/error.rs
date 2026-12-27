//! 桌面与 MCP 共享的业务错误。外部只返回稳定代码和无敏感信息的恢复建议。

use sea_orm::{DbErr, RuntimeErr, SqlxError};
use serde::Serialize;

/// 供桌面端翻译和外部工具判断的业务错误。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Issue {
    /// 与展示语言无关的稳定标识。
    pub code: &'static str,
    /// 智能体可直接展示的恢复建议。
    pub message: &'static str,
}

/// 所有可预期的业务失败均以同一格式传出。
pub type Result<T> = std::result::Result<T, Issue>;

impl Issue {
    /// 错误提示可由桌面语言包按代码翻译。
    pub const fn new(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }

    /// 仅记录数据库阶段和驱动的结构化错误，禁止记录原始 SQL、参数和用户目录。
    pub fn database(phase: &str, error: DbErr) -> Self {
        let detail = match &error {
            DbErr::Conn(RuntimeErr::SqlxError(e))
            | DbErr::Exec(RuntimeErr::SqlxError(e))
            | DbErr::Query(RuntimeErr::SqlxError(e)) => match e.as_ref() {
                SqlxError::Database(driver) => driver.code().map(|code| format!(" SQLite {code}")),
                SqlxError::Io(io) => Some(format!(" I/O {:?}", io.kind())),
                _ => None,
            },
            DbErr::ConnectionAcquire(reason) => Some(format!(" {reason:?}")),
            _ => None,
        };
        log::error!("网站库{phase}失败{}", detail.unwrap_or_default());
        DATABASE
    }
}

/// 常规读写按 SeaORM 的失败阶段归类，客户端始终使用同一个业务错误码。
impl From<DbErr> for Issue {
    fn from(error: DbErr) -> Self {
        let phase = match error {
            DbErr::Conn(_) | DbErr::ConnectionAcquire(_) => "建立连接",
            DbErr::Migration(_) => "迁移",
            DbErr::Exec(_) => "执行语句",
            DbErr::Query(_) => "查询",
            DbErr::Type(_) | DbErr::Json(_) => "解析数据",
            DbErr::RecordNotFound(_) => "定位记录",
            _ => "处理数据",
        };
        Self::database(phase, error)
    }
}

/// 本地数据库暂不可用时保留原文件和独立诊断入口。
pub const DATABASE: Issue = Issue::new(
    "DATABASE_ERROR",
    "无法访问网站库，请检查磁盘空间和写入权限，重启唤页后重试。",
);
/// 记录可能已由其他入口移除。
pub const MISSING: Issue = Issue::new("SITE_NOT_FOUND", "网站已移除，请刷新网站列表。");
/// 已登记或正在使用的端口不能被静默替换。
pub const PORT_BUSY: Issue = Issue::new(
    "PORT_IN_USE",
    "端口已被占用或保留，请释放端口或为网站指定其他端口。",
);
/// 入口缺失或返回异常时保留网站配置。
pub const START_FAILED: Issue =
    Issue::new("START_FAILED", "静态服务未能就绪，请检查入口和运行日志。");
/// 用户停止或退出时终止未完成的操作。
pub const CANCELLED: Issue = Issue::new("CANCELLED", "操作已取消。");
/// 只有停止后才可以修改启动配置。
pub const RUNNING: Issue = Issue::new("SITE_RUNNING", "请先停止网站再修改运行配置。");
/// 网页服务依然可用，浏览器失败只影响本次打开操作。
pub const OPEN_FAILED: Issue = Issue::new(
    "OPEN_FAILED",
    "网站正在运行，浏览器未能打开，请复制地址访问。",
);
