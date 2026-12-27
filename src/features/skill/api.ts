import { invoke } from "@tauri-apps/api/core";

/** 当前用户的全局 Skill 与随包版本比较后的状态。 */
export type SkillStatus = "missing" | "updateAvailable" | "installed" | "unreadable";

/** 文件写入与本机服务启动分别反馈，端口冲突不会撤销已经安装的文件。 */
interface InstallResult {
  /** 本机文件的最终状态。 */
  status: SkillStatus;
  /** 服务启动失败时由 Rust 返回可翻译的错误码。 */
  mcpError: string | null;
}

/** 仅检查版本，不写入用户目录。 */
export function skillStatus() {
  return invoke<SkillStatus>("skill_status");
}

/** 安装或更新全局 Skill，并由桌面端确保本机 MCP 可用。 */
export function installSkill() {
  return invoke<InstallResult>("install_skill");
}
