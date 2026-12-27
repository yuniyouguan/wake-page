import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { desktop } from "@/lib/desktop";
import { invoke } from "@tauri-apps/api/core";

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

/** 统一首次启动引导、版本检查、安装与重试，弹窗组件只处理展示。 */
export function useSkillInstallation() {
  const { te } = useI18n();
  /** 写入期间保留按钮焦点，阻止重复提交。 */
  const busy = ref(false);
  /** 是否显示指向安装按钮的轻量提示。 */
  const open = ref(false);
  /** 版本以本机文件为准，不将上次检测结果写入偏好设置。 */
  const status = ref<SkillStatus>("missing");
  /** 同版和更高版本都能直接查看用法。 */
  const installed = computed(() => status.value === "installed");
  /** 读写失败或服务不可用时，在原位置说明如何重试。 */
  const issue = ref("");

  onMounted(async () => {
    if (!desktop) return;
    const current = await invoke<SkillStatus>("skill_status").catch(() => "unreadable" as const);
    if (busy.value || open.value) return;
    status.value = current;
    if (current === "missing" && !localStorage.getItem(guideKey)) open.value = true;
  });

  /** 点击关闭、按 Esc 或离开引导后，下次启动不再自动弹出。 */
  function setOpen(visible: boolean) {
    if (busy.value) return;
    open.value = visible;
    if (!visible && desktop) localStorage.setItem(guideKey, "true");
  }

  /** 在 Reka 切换弹层前处理安装和更新，写入成功后直接显示重启提示。 */
  async function install() {
    if (!desktop || busy.value || (installed.value && open.value && !issue.value)) return;
    busy.value = true;
    issue.value = "";
    localStorage.setItem(guideKey, "true");
    try {
      const result = await invoke<InstallResult>("install_skill");
      status.value = result.status;
      issue.value = result.mcpError ?? (result.status === "unreadable" ? "unreadable" : "");
    } catch (cause) {
      const code = String(cause);
      issue.value = te("skill.errors." + code) ? code : "SKILL_WRITE_FAILED";
    } finally {
      busy.value = false;
      open.value = true;
    }
  }

  return { status, busy, open, installed, issue, setOpen, install };
}
