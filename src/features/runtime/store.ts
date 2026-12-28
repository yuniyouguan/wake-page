import { invoke } from "@tauri-apps/api/core";
import { defineStore } from "pinia";
import { reactive } from "vue";
import { useLogsStore } from "@/features/logs/store";
import { starting, type Action, type Live } from "@/features/runtime/types";
import { useSitesStore } from "@/features/sites/store";
import { useDesktopStore } from "@/stores/desktop";
import { useNoticeStore } from "@/stores/notice";

/** 运行操作只依赖稳定标识和最新的运行状态。 */
type RuntimeSite = { id: string; live: Live };

/** 卡片、菜单、搜索与详情共享运行请求。实际句柄和状态只由 Rust 持有。 */
export const useRuntimeStore = defineStore("runtime", () => {
  /** 记录已发起的本地请求，同站可由停止动作打断启动。 */
  const pending = reactive(new Map<string, Action>());
  /** 浏览器打开失败等独立操作错误。 */
  const notice = useNoticeStore();
  /** 主窗口的原生事件订阅状态。 */
  const shell = useDesktopStore();
  /** 订阅不可用时，主动读取命令完成后的网站状态。 */
  const sites = useSitesStore();
  /** 仅通知已打开的日志查看器。 */
  const logs = useLogsStore();

  /** 允许来自任一入口的取消操作。 */
  function busy(site: RuntimeSite) {
    return pending.has(site.id) || starting(site.live.status) || site.live.status === "stopping";
  }

  /** 卡片、列表、菜单和详情使用同一个动作判断。停止可以打断进行中的启动。 */
  function controls(site: RuntimeSite) {
    const running = site.live.status === "running";
    const canCancel = starting(site.live.status);
    return {
      running,
      canCancel,
      busy: busy(site),
      openLabel: running ? "sites.open" : "sites.launch",
      stopLabel: canCancel ? "dialogs.cancel" : "sites.stop",
    };
  }

  /** 同一动作只提交一次。和 MCP 一样，由原生事件同步操作期间和完成后的状态。 */
  async function control(id: string, action: Action) {
    const active = pending.get(id);
    if (active && (action !== "stop" || active === "stop")) return;
    pending.set(id, action);
    try {
      await invoke("control_site", { id, action });
    } catch (cause) {
      if ((cause as { code?: string })?.code !== "CANCELLED") notice.report(cause);
    }
    // 停止接管了尚未完成的启动时，由停止命令收尾。
    if (pending.get(id) !== action) return;
    pending.delete(id);
    // 打开浏览器失败时，网站本身仍可能已经就绪。
    if (!shell.listening) {
      void logs.notifyHistory();
      await sites.reload();
    }
  }

  return { busy, controls, control };
});
