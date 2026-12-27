import { invoke } from "@tauri-apps/api/core";
import type { Window as TauriWindow } from "@tauri-apps/api/window";
import { onUnmounted, ref, watchEffect } from "vue";
import { useI18n } from "vue-i18n";
import { useSitesStore } from "@/stores/sites";

/** 跟随界面语言和弹窗状态更新 Windows 托盘，返回关闭按钮是否已切换为收起。 */
export function useSystemTray(appWindow: TauriWindow | null) {
  const ready = ref(false);
  if (!appWindow || !import.meta.env.WINDOWS) return ready;

  const { t } = useI18n();
  const sites = useSitesStore();
  const subscription = appWindow.listen<"search" | "add">("tray-action", ({ payload }) => {
    if (sites.canOpenDialog) sites.dialog = payload;
  });
  onUnmounted(() => { void subscription.then(unlisten => unlisten()); });

  watchEffect(async () => {
    const menu = {
      search: t("app.search"),
      add: t("sites.add"),
      quit: t("tray.quit"),
      canOpen: sites.canOpenDialog,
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
