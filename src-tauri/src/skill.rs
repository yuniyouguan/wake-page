//! 随应用分发单文件 Skill。注册 MCP 的配置和步骤由 Skill 提供给用户的 Agent。

use crate::mcp::McpState;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::LazyLock,
};

/// 打包时嵌入说明文件，安装不依赖网络或外部脚本。
const CONTENT: &str = include_str!("../skills/wakepage/SKILL.md");

/// 版本只在随包 Skill 的文件头维护，独立于唤页的应用版本。
static BUNDLED_VERSION: LazyLock<Version> =
    LazyLock::new(|| version(CONTENT).expect("随包 Skill 必须声明有效的 metadata.version"));

/// 标题栏根据本机 Skill 的版本决定操作，启动检查不写入文件。
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum SkillStatus {
    /// 用户还未安装。
    Missing,
    /// 早期无版本号的文件或低于随包版本的 Skill 可以一键更新。
    UpdateAvailable,
    /// 本机版本等于或高于随包版本，无需改写。
    Installed,
    /// 文件存在但当前用户无法检查。
    Unreadable,
}

/// 固定在当前用户的技能目录中，前端不能指定其他写入位置。
fn path() -> Result<PathBuf, &'static str> {
    std::env::home_dir()
        .map(|mut home| {
            home.extend([".agents", "skills", "wakepage", "SKILL.md"]);
            home
        })
        .ok_or("HOME_UNAVAILABLE")
}

/// SKILL.md 的第一个 YAML 文档是文件头，只读取 metadata.version，忽略正文示例。
fn version(content: &str) -> Option<Version> {
    let header = yaml_serde::Deserializer::from_str(content).next()?;
    let data = yaml_serde::Value::deserialize(header).ok()?;
    data.get("metadata")?.get("version")?.as_str()?.parse().ok()
}

/// 用语义版本优先级判断是否更新，构建标记和正文差异不触发覆盖。
fn status(path: &Path) -> SkillStatus {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return SkillStatus::Missing,
        Err(_) => return SkillStatus::Unreadable,
    };
    match version(&content) {
        Some(local) if local.cmp_precedence(&BUNDLED_VERSION).is_ge() => SkillStatus::Installed,
        _ => SkillStatus::UpdateAvailable,
    }
}

/// 点击时重新检查版本，先写完同目录临时文件，再原子替换安装目标。
fn install(target: &Path) -> io::Result<SkillStatus> {
    let current = status(target);
    if !matches!(current, SkillStatus::Missing | SkillStatus::UpdateAvailable) {
        return Ok(current);
    }
    let directory = target.parent().expect("Skill 文件固定在用户技能目录中");
    fs::create_dir_all(directory)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    file.write_all(CONTENT.as_bytes())?;
    file.persist(target)?;
    Ok(SkillStatus::Installed)
}

/// 启动时只读取文件状态，供标题栏决定是否显示首次使用指引。
#[tauri::command]
pub async fn skill_status() -> Result<SkillStatus, &'static str> {
    Ok(status(&path()?))
}

/// 用户点击后才安装或更新。即使本机端口暂时被占用，也保留已写入的 Skill。
#[tauri::command]
pub async fn install_skill(mcp: tauri::State<'_, McpState>) -> Result<SkillStatus, &'static str> {
    let result = install(&path()?).map_err(|_| "SKILL_WRITE_FAILED")?;
    if result == SkillStatus::Installed {
        mcp.ensure_running().await?;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 首次安装完整写入随包 Skill，其 MCP 地址与实际监听地址一致。
    #[test]
    fn installs_bundled_skill_in_a_new_directory() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("wakepage/SKILL.md");
        assert_eq!(status(&target), SkillStatus::Missing);
        assert!(!target.exists());
        assert_eq!(install(&target).unwrap(), SkillStatus::Installed);
        assert_eq!(fs::read_to_string(&target).unwrap(), CONTENT);
        assert_eq!(status(&target), SkillStatus::Installed);
        assert!(CONTENT.contains(&crate::mcp::endpoint()));
    }

    /// 旧版启动检查保持只读，正文中的示例版本不能冒充文件头版本。
    #[test]
    fn upgrades_legacy_and_older_skills_only_on_request() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("SKILL.md");
        for old in [
            "---\nname: wakepage\n---\nmetadata:\n  version: \"99.0.0\"",
            "---\r\nmetadata:\r\n  version: '0.10.0'\r\n---\r\n旧版说明",
        ] {
            fs::write(&target, old).unwrap();
            assert_eq!(status(&target), SkillStatus::UpdateAvailable);
            assert_eq!(fs::read_to_string(&target).unwrap(), old);
            assert_eq!(install(&target).unwrap(), SkillStatus::Installed);
            assert_eq!(fs::read_to_string(&target).unwrap(), CONTENT);
        }
    }

    /// 即使启动后文件被其他客户端更新，点击时也不能覆盖相同或更新的版本。
    #[test]
    fn keeps_current_and_newer_skills_even_if_the_body_differs() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("SKILL.md");
        let current = &*BUNDLED_VERSION;
        let newer = Version::new(current.major + 1, 0, 0);
        for local in [current, &newer] {
            let content = format!("---\nmetadata:\n  version: \"{local}\"\n---\n本机说明");
            fs::write(&target, &content).unwrap();
            assert_eq!(status(&target), SkillStatus::Installed);
            assert_eq!(install(&target).unwrap(), SkillStatus::Installed);
            assert_eq!(fs::read_to_string(&target).unwrap(), content);
        }
    }
}
