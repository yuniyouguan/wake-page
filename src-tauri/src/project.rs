//! 阶段 A 只读取指定目录的静态入口和标题，不遍历子目录或执行项目代码。

use dom_query::Document;
use serde::Serialize;
use serde_json::Value;
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};
use tauri_plugin_dialog::DialogExt;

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
const ABSOLUTE_REQUIRED: Issue = Issue {
    code: "ABSOLUTE_PATH_REQUIRED",
    message: "请提供本机文件夹或 index.html 的绝对路径。",
};

/// 指定的文件或目录已不存在。
const NOT_FOUND: Issue = Issue {
    code: "PROJECT_NOT_FOUND",
    message: "找不到指定的项目，请确认路径是否正确。",
};

/// 用户选中了其他文件，或目录中缺少静态主页。
const NO_ENTRY: Issue = Issue {
    code: "INDEX_REQUIRED",
    message: "请选择 index.html 文件，或直接包含它的文件夹。",
};

/// 源码需要构建，直接打开源码中的入口会误报成功。
const NEEDS_BUILD: Issue = Issue {
    code: "BUILD_REQUIRED",
    message: "检测到 Vite 源码。当前只支持静态网站，请改选已构建的 dist 目录。",
};

/// 读取文件时的权限或磁盘问题。
const UNREADABLE: Issue = Issue {
    code: "PROJECT_UNREADABLE",
    message: "无法读取项目，请检查文件和目录的访问权限。",
};

/// 只有确定是 Vite 工程时才引导用户选择构建产物，允许普通静态站点带有 package.json。
fn uses_vite(root: &Path) -> bool {
    let Ok(file) = File::open(root.join("package.json")) else {
        return false;
    };
    let Ok(package) = serde_json::from_reader::<_, Value>(io::BufReader::new(file)) else {
        return false;
    };
    ["dependencies", "devDependencies"]
        .iter()
        .any(|key| package[*key].get("vite").is_some())
        || package["scripts"].as_object().is_some_and(|scripts| {
            scripts
                .values()
                .filter_map(Value::as_str)
                .any(|command| command.split_whitespace().next() == Some("vite"))
        })
}

/// 只解析页面开头的标题，避免把内嵌大图片或整页源码交给智能体。
fn page_title(file: File) -> Result<String, Issue> {
    let mut header = Vec::new();
    file.take(64 * 1024)
        .read_to_end(&mut header)
        .map_err(|_| UNREADABLE)?;
    let html = String::from_utf8_lossy(&header);
    let title = Document::from(html.as_ref())
        .select_single("head > title")
        .text();
    Ok(title.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// 检查文件或所在目录。两个入口得到相同的根路径、名称和错误语义。
fn inspect(path: &Path) -> Result<Project, Issue> {
    if !path.is_absolute() {
        return Err(ABSOLUTE_REQUIRED);
    }
    // 在读取文件前排除 UNC 和设备路径，避免由一次本机检测触发网络访问。
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        if !matches!(path.components().next(), Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
        {
            return Err(ABSOLUTE_REQUIRED);
        }
    }
    let selected = dunce::canonicalize(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => NOT_FOUND,
        _ => UNREADABLE,
    })?;
    let root = if selected.is_dir() {
        selected
    } else if selected.file_name().is_some_and(|name| name == ENTRY) {
        selected.parent().ok_or(NO_ENTRY)?.to_owned()
    } else {
        return Err(NO_ENTRY);
    };
    if uses_vite(&root) {
        return Err(NEEDS_BUILD);
    }
    let entry = root.join(ENTRY);
    let info = fs::symlink_metadata(&entry).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => NO_ENTRY,
        _ => UNREADABLE,
    })?;
    if !info.is_file() {
        return Err(NO_ENTRY);
    }
    let mut name = page_title(File::open(entry).map_err(|_| UNREADABLE)?)?;
    if name.is_empty() {
        name = root
            .file_name()
            .unwrap_or_else(|| ENTRY.as_ref())
            .to_string_lossy()
            .into_owned();
    }
    Ok(Project { root, name })
}

/// 桌面和 MCP 调用同一检查逻辑，磁盘读取不占用界面或 HTTP 任务的线程。
#[tauri::command]
pub async fn inspect_project(path: PathBuf) -> Result<Project, Issue> {
    tokio::task::spawn_blocking(move || inspect(&path))
        .await
        .map_err(|_| UNREADABLE)?
}

/// 只向本机用户显示原生文件选择器，取消时不改变表单。
#[tauri::command]
pub async fn choose_index(window: tauri::WebviewWindow) -> Result<Option<PathBuf>, Issue> {
    let file = tokio::task::spawn_blocking(move || {
        window
            .dialog()
            .file()
            .set_parent(&window)
            .add_filter("HTML", &["html"])
            .blocking_pick_file()
    })
    .await
    .map_err(|_| UNREADABLE)?;
    file.map(|file| file.into_path().map_err(|_| UNREADABLE))
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证路径等价性、中文与 HTML 实体，并确保检测不会在项目中创建文件。
    #[test]
    fn directory_and_index_are_the_same_read_only_project() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("我的 账本");
        fs::create_dir(&root).unwrap();
        let index = root.join(ENTRY);
        fs::write(
            &index,
            "<!--<title>忽略</title>--><TITLE> 收入 &amp; 支出 </TITLE>",
        )
        .unwrap();
        let project = inspect(&index).unwrap();
        assert_eq!(project, inspect(&root).unwrap());
        assert_eq!(project.name, "收入 & 支出");
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }

    /// 不用相邻文件、其他 HTML 或同名文件夹冒充首页。
    #[test]
    fn only_accepts_the_selected_index_file() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let other = root.join("about.html");
        assert_eq!(inspect(&other), Err(NOT_FOUND));
        fs::write(&other, "about").unwrap();
        assert_eq!(inspect(root), Err(NO_ENTRY));
        fs::create_dir(root.join(ENTRY)).unwrap();
        assert_eq!(inspect(root), Err(NO_ENTRY));
        assert_eq!(inspect(&other), Err(NO_ENTRY));
        assert_eq!(inspect(Path::new(".")), Err(ABSOLUTE_REQUIRED));
    }

    /// 源码中的 index.html 不能误判为静态成品，构建目录可独立检查。
    #[test]
    fn distinguishes_vite_sources_from_static_output() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let dist = root.join("dist");
        fs::create_dir(&dist).unwrap();
        for path in [root, dist.as_path()] {
            fs::write(path.join(ENTRY), "<p>页面</p>").unwrap();
        }
        fs::write(
            root.join("package.json"),
            r#"{"devDependencies":{"vite":"8"}}"#,
        )
        .unwrap();
        assert_eq!(inspect(&root.join(ENTRY)), Err(NEEDS_BUILD));
        assert_eq!(inspect(&dist).unwrap().name, "dist");
    }
}
