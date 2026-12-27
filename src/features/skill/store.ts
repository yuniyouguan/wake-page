import { invoke } from "@tauri-apps/api/core";
import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { i18n } from "@/i18n";
import { desktop } from "@/lib/desktop";

/** 当前用户的全局 Skill 与随包版本比较后的状态。 */
type SkillStatus = "missing" | "updateAvailable" | "installed" | "unreadable";

/** 文件写入与本机服务启动分别反馈，端口冲突不会撤销已经安装的文件。 */
interface InstallResult {
  /** 本机文件的最终状态。 */
  status: SkillStatus;
  /** 服务启动失败时由 Rust 返回可翻译的错误码。 */
  mcpError: string | null;
}

/** 用户已看过引导。安装状态始终以实际文件为准。 */
const guideKey = "wakepage.skillGuideSeen";

/** 管理当前用户的 Skill 版本、安装结果和首次使用记录。 */
export const useSkillStore = defineStore("skill", () => {
  /** 写入期间保留按钮焦点，阻止重复提交。 */
  const busy = ref(false);
  /** 版本以本机文件为准，不将上次检测结果写入偏好设置。 */
  const status = ref<SkillStatus>("missing");
  /** 同版和更高版本都能直接查看用法。 */
  const installed = computed(() => status.value === "installed");
  /** 读写失败或服务不可用时，在原位置说明如何重试。 */
  const issue = ref("");

  /** 读取当前文件，返回是否需要首次引导，避免慢查询覆盖稍后的安装结果。 */
  async function check() {
    if (!desktop) return false;
    const previous = status.value;
    const current = await invoke<SkillStatus>("skill_status").catch(() => "unreadable" as const);
    if (busy.value || status.value !== previous || issue.value) return false;
    status.value = current;
    return current === "missing" && !localStorage.getItem(guideKey);
  }

  /** 点击关闭、按 Esc 或离开引导后，下次启动不再自动弹出。 */
  function dismissGuide() {
    if (desktop) localStorage.setItem(guideKey, "true");
  }

  /** 安装和更新使用同一条命令，MCP 失败时保留已安装状态。 */
  async function install() {
    if (!desktop || busy.value) return;
    busy.value = true;
    issue.value = "";
    dismissGuide();
    try {
      const result = await invoke<InstallResult>("install_skill");
      status.value = result.status;
      issue.value = result.mcpError ?? (result.status === "unreadable" ? "unreadable" : "");
    } catch (cause) {
      const code = String(cause);
      issue.value = i18n.global.te("skill.errors." + code) ? code : "SKILL_WRITE_FAILED";
    } finally {
      busy.value = false;
    }
  }

  return { status, busy, installed, issue, check, dismissGuide, install };
});
