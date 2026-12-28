import { Channel, invoke } from "@tauri-apps/api/core";
import { defineStore } from "pinia";
import { computed, ref, shallowRef } from "vue";
import { desktop } from "@/lib/desktop";
import { i18n } from "@/i18n";

interface Available {
  version: string;
  notes: string | null;
  notesZh: string | null;
}

type Progress =
  | { phase: "downloading"; downloaded: number; total: number | null }
  | { phase: "verifying" | "installing" };

const autoKey = "wakepage.autoCheckUpdates";

/** 标题栏、设置和更新弹窗共享一次检查，关闭弹窗不会中断已确认的下载。 */
export const useUpdatesStore = defineStore("updates", () => {
  const supported = desktop && import.meta.env.WINDOWS;
  const automatic = ref(localStorage.getItem(autoKey) !== "false");
  const checking = ref(false);
  const available = shallowRef<Available | null>(null);
  const notes = computed(() => {
    const release = available.value;
    if (i18n.global.locale.value === "zh-CN" && release?.notesZh) return release.notesZh;
    return release?.notes;
  });
  const progress = shallowRef<Progress>();
  const error = ref("");
  // 镜像变化、验签或检查失败后，必须重新确认最新的更新清单。
  const canInstall = computed(() => !!available.value && !["check", "changed", "verification"].includes(error.value));

  function setAutomatic(enabled: boolean) {
    automatic.value = enabled;
    localStorage.setItem(autoKey, String(enabled));
  }

  async function check() {
    if (!supported || checking.value || progress.value) return;
    checking.value = true;
    error.value = "";
    try {
      available.value = await invoke<Available | null>("check_update");
    } catch {
      // 一次网络故障不撤销上次已确认的可用版本。
      error.value = "check";
    } finally {
      checking.value = false;
    }
  }

  async function install() {
    const release = available.value;
    if (!release || !canInstall.value || checking.value || progress.value) return;
    error.value = "";
    progress.value = { phase: "downloading", downloaded: 0, total: null };
    const channel = new Channel<Progress>(event => {
      if (progress.value) progress.value = event;
    });
    try {
      await invoke("install_update", { version: release.version, progress: channel });
    } catch (cause) {
      const code = String(cause);
      error.value = i18n.global.te("updates.errors." + code) ? code : "install";
    } finally {
      progress.value = undefined;
    }
  }

  return { supported, automatic, checking, available, notes, progress, error, canInstall, setAutomatic, check, install };
});
