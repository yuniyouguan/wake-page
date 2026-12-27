//! 本地静态入口的只读检查，桌面端和 MCP 共用相同的识别与错误规则。

use super::model::{
    ABSOLUTE_REQUIRED, ENTRY, Issue, NEEDS_BUILD, NO_ENTRY, NOT_FOUND, Project, UNREADABLE,
};
use dom_query::Document;
use serde_json::Value;
use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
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
pub(super) fn from_path(path: &Path) -> Result<Project, Issue> {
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
        let project = from_path(&index).unwrap();
        assert_eq!(project, from_path(&root).unwrap());
        assert_eq!(project.name, "收入 & 支出");
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }

    /// 不用相邻文件、其他 HTML 或同名文件夹冒充首页。
    #[test]
    fn only_accepts_the_selected_index_file() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let other = root.join("about.html");
        assert_eq!(from_path(&other), Err(NOT_FOUND));
        fs::write(&other, "about").unwrap();
        assert_eq!(from_path(root), Err(NO_ENTRY));
        fs::create_dir(root.join(ENTRY)).unwrap();
        assert_eq!(from_path(root), Err(NO_ENTRY));
        assert_eq!(from_path(&other), Err(NO_ENTRY));
        assert_eq!(from_path(Path::new(".")), Err(ABSOLUTE_REQUIRED));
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
        assert_eq!(from_path(&root.join(ENTRY)), Err(NEEDS_BUILD));
        assert_eq!(from_path(&dist).unwrap().name, "dist");
    }
}
