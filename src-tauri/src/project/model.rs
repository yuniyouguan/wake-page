//! 桌面命令和 MCP 共用的静态项目描述与错误约定。

use serde::Serialize;
use std::path::PathBuf;

/// 文件选择和 MCP 共用的静态入口。
pub const ENTRY: &str = "index.html";

/// 静态项目的检查结果。名称只用作建议，不覆盖用户填写的内容。
#[derive(Debug, PartialEq, Serialize)]
pub struct Project {
    /// 消除相对路径和 Windows 扩展路径前缀后的项目目录。
    pub root: PathBuf,
    /// 从网页标题或目录名得到的建议名称。
    pub name: String,
}

/// 供桌面端翻译和外部工具判断的检测错误。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Issue {
    /// 与展示语言无关的稳定标识。
    pub code: &'static str,
    /// 智能体可直接展示的恢复建议。
    pub message: &'static str,
}

/// 外部调用必须指定本机绝对路径，避免按唤页的启动目录猜测。
pub(super) const ABSOLUTE_REQUIRED: Issue = Issue {
    code: "ABSOLUTE_PATH_REQUIRED",
    message: "请提供本机文件夹或 index.html 的绝对路径。",
};

/// 指定的文件或目录已不存在。
pub(super) const NOT_FOUND: Issue = Issue {
    code: "PROJECT_NOT_FOUND",
    message: "找不到指定的项目，请确认路径是否正确。",
};

/// 用户选中了其他文件，或目录中缺少静态主页。
pub(super) const NO_ENTRY: Issue = Issue {
    code: "INDEX_REQUIRED",
    message: "请选择 index.html 文件，或直接包含它的文件夹。",
};

/// 源码需要构建，直接打开源码中的入口会误报成功。
pub(super) const NEEDS_BUILD: Issue = Issue {
    code: "BUILD_REQUIRED",
    message: "检测到 Vite 源码。当前只支持静态网站，请改选已构建的 dist 目录。",
};

/// 读取文件时的权限或磁盘问题。
pub const UNREADABLE: Issue = Issue {
    code: "PROJECT_UNREADABLE",
    message: "无法读取项目，请检查文件和目录的访问权限。",
};
