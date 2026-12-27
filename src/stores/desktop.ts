import { invoke } from "@tauri-apps/api/core";
import { defineStore } from "pinia";
import { getCurrentScope, onScopeDispose, ref, watchEffect } from "vue";
import { i18n } from "@/i18n";
import { appWindow } from "@/lib/desktop";
import { useNoticeStore } from "@/stores/notice";
import { type DialogEntry, useSitePanelsStore } from "@/stores/sitePanels";

/** 原生端只传递变更种类，业务数据由各自的 Store 读取。 */
type Change = "sites" | "traffic" | "history" | "cover" | "storageWarning";

/** 主窗口、托盘和剪贴板的系统操作。订阅随调用方的作用域释放。 */
export const useDesktopStore = defineStore("desktop", () => {
  /** 订阅成功后，本地写入和 MCP 变更共用同一条通知路径。 */
  const listening = ref(false);
  /** 托盘创建成功后关闭按钮实际收起窗口。 */
  const trayReady = ref(false);
  /** 拖拽贴靠、标题栏双击和系统快捷键都可能改变窗口状态。 */
  const maximized = ref(false);
  /** 原生订阅失败时告知用户，仍允许主动读取网站库。 */
  const notice = useNoticeStore();

  /** 先订阅再读取，避免首次快照与接收变更之间出现空档。 */
  async function watchLibrary(change: (kind: Change) => void, sync: () => void) {
    if (!appWindow) return;
    const scope = getCurrentScope()!;
    const stop = await appWindow.listen<Change>("library-changed", ({ payload }) => change(payload)).catch(notice.report);
    // 注册期间窗口可能已卸载，此时立即释放，不再触发首屏请求。
    if (!scope.active) return stop?.();
    listening.value = !!stop;
    scope.run(() => onScopeDispose(() => {
      listening.value = false;
      stop?.();
    }));
    sync();
  }

  /** 同步自绘标题栏图标，保留系统自身的窗口控制行为。 */
  function watchWindow() {
    if (!appWindow) return;
    const current = appWindow;
    /** 以操作系统的实际结果为准。 */
    async function sync() {
      maximized.value = await current.isMaximized();
    }
    void sync();
    const subscription = current.onResized(sync);
    onScopeDispose(() => { void subscription.then(unlisten => unlisten()); });
  }

  /** 关闭交给原生窗口事件决定收起到托盘还是退出。 */
  function controlWindow(action: "minimize" | "toggleMaximize" | "close") {
    return appWindow?.[action]();
  }

  /** 首次显示菜单前接好快捷操作，之后跟随语言和弹层状态更新。 */
  function watchTray() {
    if (!appWindow || !import.meta.env.WINDOWS) return;
    const panels = useSitePanelsStore();
    const subscription = appWindow.listen<DialogEntry>("tray-action", ({ payload }) => panels.showDialog(payload));
    onScopeDispose(() => { void subscription.then(unlisten => unlisten(), () => {}); });
    watchEffect(async () => {
      const { t } = i18n.global;
      const menu = {
        search: t("app.search"), add: t("sites.add"), quit: t("tray.quit"), canOpen: panels.canOpenDialog,
      };
      try {
        await subscription;
        await invoke("sync_tray", menu);
        trayReady.value = true;
      } catch (error) {
        console.error("无法同步系统托盘", error);
      }
    });
  }

  /** 只写入用户选择的文本，复制结果由触发控件就地反馈。 */
  function copyText(text: string) {
    return navigator.clipboard.writeText(text);
  }

  return { listening, trayReady, maximized, watchLibrary, watchWindow, controlWindow, watchTray, copyText };
});
