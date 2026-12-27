import { invoke } from "@tauri-apps/api/core";
import { onUnmounted, ref, watchEffect } from "vue";
import { useI18n } from "vue-i18n";
import { appWindow } from "@/lib/desktop";
import { type DialogEntry, useSitePanelsStore } from "@/stores/sitePanels";

/** 跟随界面语言和弹窗状态更新 Windows 托盘，返回关闭按钮是否已切换为收起。 */
export function useSystemTray() {
  const ready = ref(false);
  if (!appWindow || !import.meta.env.WINDOWS) return ready;

  const { t } = useI18n();
  const panels = useSitePanelsStore();
  const subscription = appWindow.listen<DialogEntry>("tray-action", ({ payload }) => {
    panels.showDialog(payload);
  });
  onUnmounted(() => { void subscription.then(unlisten => unlisten()); });

  watchEffect(async () => {
    const menu = {
      search: t("app.search"),
      add: t("sites.add"),
      quit: t("tray.quit"),
      canOpen: panels.canOpenDialog,
    };
    try {
      // 首次展示菜单前先接好事件，避免第一次点击丢失。
      await subscription;
      await invoke("sync_tray", menu);
      ready.value = true;
    } catch (error) {
      console.error("无法同步系统托盘", error);
    }
  });
  return ready;
}
