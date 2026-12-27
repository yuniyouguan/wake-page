//! 在临时目录验证安装和升级，不写入本机的全局技能目录。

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
        "---\r\nmetadata:\r\n  version: '1.0.0'\r\n---\r\n旧版只读检测说明",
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
