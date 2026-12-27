//! 本地静态入口的只读检查，桌面端和 MCP 共用相同的识别与错误规则。

use super::model::{
    ABSOLUTE_REQUIRED, ENTRY, NEEDS_BUILD, NO_ENTRY, NOT_FOUND, Project, Scope, UNREADABLE,
};
use crate::error::Issue;
use dom_query::Document;
use serde_json::Value;
use std::{
    fs::File,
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

/// 规范化首次选择，保留访问范围，仅对目录读取项目说明文件。
pub(super) fn from_path(path: &Path, entry: Option<&str>) -> Result<Project, Issue> {
    if !path.is_absolute() {
        return Err(ABSOLUTE_REQUIRED);
    }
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
    let (root, scope, manifest, explicit) = if selected.is_dir() {
        let config = super::manifest::read(&selected)?;
        (selected, Scope::Directory, config, entry.map(String::from))
    } else {
        let name = selected
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or(NO_ENTRY)?;
        if entry.is_some_and(|value| value != name) {
            return Err(NO_ENTRY);
        }
        (
            selected.parent().ok_or(NO_ENTRY)?.to_owned(),
            Scope::File,
            Default::default(),
            Some(name.to_owned()),
        )
    };
    if uses_vite(&root) {
        return Err(NEEDS_BUILD);
    }
    let requested = explicit.or(manifest.entry).unwrap_or_else(|| ENTRY.into());
    let entry = super::resource(&root, &requested).ok_or(NO_ENTRY)?;
    if !entry
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("html"))
    {
        return Err(NO_ENTRY);
    }
    let relative = entry
        .strip_prefix(&root)
        .ok()
        .and_then(Path::to_str)
        .ok_or(NO_ENTRY)?
        .to_owned();
    let mut name = page_title(File::open(entry).map_err(|_| UNREADABLE)?)?;
    if name.is_empty() {
        name = root
            .file_name()
            .unwrap_or_else(|| ENTRY.as_ref())
            .to_string_lossy()
            .into_owned();
    }
    Ok(Project {
        root,
        scope,
        driver: super::STATIC_DRIVER,
        entry: relative.replace('\\', "/"),
        name: manifest
            .name
            .filter(|v| !v.trim().is_empty())
            .unwrap_or(name),
        category: manifest.category,
        open_mode: manifest.open_mode,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    /// 使用默认入口验证显式选择的本地路径。
    fn from_path(path: &Path) -> Result<Project, Issue> {
        super::from_path(path, None)
    }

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
        let directory = from_path(&root).unwrap();
        assert_eq!(project.root, directory.root);
        assert_eq!(project.name, directory.name);
        assert_eq!(project.scope, Scope::File);
        assert_eq!(directory.scope, Scope::Directory);
        assert_eq!(project.name, "收入 & 支出");
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }

    /// 明确指定的其他 HTML 可单独添加，不能自动替代缺失的默认首页。
    #[test]
    fn single_html_does_not_grant_directory_access() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let other = root.join("about.html");
        assert_eq!(from_path(&other), Err(NOT_FOUND));
        fs::write(&other, "about").unwrap();
        assert_eq!(from_path(root), Err(NO_ENTRY));
        fs::create_dir(root.join(ENTRY)).unwrap();
        assert_eq!(from_path(root), Err(NO_ENTRY));
        assert_eq!(from_path(&other).unwrap().scope, Scope::File);
        assert_eq!(
            super::from_path(root, Some("../outside.html")),
            Err(NO_ENTRY)
        );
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
