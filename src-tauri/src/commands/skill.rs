//! 全局 Skill 的桌面操作，文件状态和 MCP 监听结果分别返回。

use crate::{
    mcp::McpState,
    skill::{self, SkillStatus},
};
use serde::Serialize;

/// 安装成功后即使端口被占用，也要保留实际文件状态，供用户重试连接。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallResult {
    /// 本次检查或写入后的 Skill 状态。
    status: SkillStatus,
    /// 仅在 Skill 已就绪但 MCP 未能启动时携带监听错误码。
    mcp_error: Option<&'static str>,
}

/// 启动时只读取文件状态，供标题栏决定是否显示首次使用指引。
#[tauri::command]
pub async fn skill_status() -> Result<SkillStatus, &'static str> {
    tokio::task::spawn_blocking(|| Ok(skill::status(&skill::path()?)))
        .await
        .unwrap_or(Ok(SkillStatus::Unreadable))
}

/// 用户点击时安装或更新，只有本机文件正常可用时才重试 MCP。
#[tauri::command]
pub async fn install_skill(mcp: tauri::State<'_, McpState>) -> Result<InstallResult, &'static str> {
    let status = tokio::task::spawn_blocking(|| {
        skill::install(&skill::path()?).map_err(|_| "SKILL_WRITE_FAILED")
    })
    .await
    .map_err(|_| "SKILL_WRITE_FAILED")??;
    let mcp_error = if status == SkillStatus::Installed {
        mcp.ensure_running().await.err()
    } else {
        None
    };
    Ok(InstallResult { status, mcp_error })
}
