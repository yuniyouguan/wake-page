import { invoke } from "@tauri-apps/api/core";
import { defineStore } from "pinia";
import { reactive } from "vue";
import { starting, type Action, type Status } from "@/features/runtime/types";
import { useNoticeStore } from "@/stores/notice";

/** 卡片、菜单、搜索与详情共享运行请求。实际句柄和状态只由 Rust 持有。 */
export const useRuntimeStore = defineStore("runtime", () => {
  /** 记录已发起的本地请求，同站可由停止动作打断启动。 */
  const pending = reactive(new Map<string, Action>());
  /** 浏览器打开失败等独立操作错误。 */
  const notice = useNoticeStore();

  /** 允许来自任一入口的取消操作。 */
  function busy(site: { id: string; status: Status }) {
    return pending.has(site.id) || starting(site.status) || site.status === "stopping";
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
    } finally {
      if (pending.get(id) === action) pending.delete(id);
    }
  }

  return { busy, control };
});
