//! 桌面命令和 MCP 共用的静态项目描述与错误约定。

use crate::error::Issue;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 文件选择和 MCP 共用的静态入口。
pub const ENTRY: &str = "index.html";

/// 静态项目的检查结果。名称只用作建议，不覆盖用户填写的内容。
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    /// 消除相对路径和 Windows 扩展路径前缀后的项目目录。
    pub root: PathBuf,
    /// 从网页标题或目录名得到的建议名称。
    pub name: String,
    /// 区分单文件与目录授权，规范化后仍须保留最初选择的范围。
    pub scope: Scope,
    /// 经过检查的项目相对入口。
    pub entry: String,
    /// 识别结果统一决定持久化和对外展示的运行驱动。
    pub driver: &'static str,
    /// 项目说明中可被用户覆盖的分类建议。
    pub category: Option<String>,
    /// 项目说明建议的打开方式，导入时检查支持情况。
    pub open_mode: Option<String>,
}

/// 静态服务只能读取用户选定范围内的文件。
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    /// 仅公开单个入口文件。
    File,
    /// 允许加载目录内的样式、脚本和图片。
    Directory,
}

impl Scope {
    /// 数据库保存可读的授权值，独立于界面语言。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Directory => "directory",
        }
    }
}

/// 外部调用必须指定本机绝对路径，避免按唤页的启动目录猜测。
pub(super) const ABSOLUTE_REQUIRED: Issue = Issue {
    code: "ABSOLUTE_PATH_REQUIRED",
    message: "请提供本机文件夹或 HTML 文件的绝对路径。",
};

/// 指定的文件或目录已不存在。
pub(super) const NOT_FOUND: Issue = Issue {
    code: "PROJECT_NOT_FOUND",
    message: "找不到指定的项目，请确认路径是否正确。",
};

/// 用户选中了其他文件，或目录中缺少静态主页。
pub(super) const NO_ENTRY: Issue = Issue {
    code: "INDEX_REQUIRED",
    message: "请选择存在的 HTML 文件，或直接包含 index.html 的文件夹。",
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
