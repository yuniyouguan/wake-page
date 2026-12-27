import { invoke } from "@tauri-apps/api/core";
import { createEventHook, useAsyncState, useDebounceFn, useIntervalFn } from "@vueuse/core";
import { defineStore } from "pinia";
import { onScopeDispose } from "vue";
import { useDesktopStore } from "@/stores/desktop";

/** 原生端返回的脱敏事件，显示和导出使用同一批数据。 */
interface RunEvent {
  /** 跨重启保留的启动批次。 */
  runId: string;
  /** 记录时间。 */
  time: number;
  /** 原生端确定的日志级别。 */
  level: string;
  /** 本次就绪或故障码。 */
  code: string;
  /** 当时实际使用的端口。 */
  port: number;
  /** 每个运行中的服务名。 */
  serviceKey: string;
}

/** 两类日志按需读取。查询结果随查看器释放，不把日志正文保存在全局状态里。 */
export const useLogsStore = defineStore("logs", () => {
  /** 复用主窗口的唯一订阅，当前没有查看器时不读运行日志。 */
  const shell = useDesktopStore();
  /** 仅通知当前打开的运行日志，VueUse 随作用域解除监听。 */
  const historyChanged = createEventHook<void>();

  /** 当前查看器只读取指定网站，旧请求完成后不会更新其他网站。 */
  function siteHistory(id: string) {
    const { state: events, error, executeImmediate: reload } = useAsyncState(
      () => invoke<RunEvent[]>("site_logs", { id }), [], { resetOnExecute: false },
    );
    const refresh = useDebounceFn(reload, 40, { maxWait: 120 });
    historyChanged.on(() => { void refresh(); });
    onScopeDispose(refresh.cancel);

    /** 清理只影响已结束的运行，订阅不可用时再主动读取。 */
    async function clear() {
      await invoke("clear_site_history", { id });
      if (!shell.listening) await reload();
    }

    return { events, error, reload, clear };
  }

  /** 应用诊断独立于网站库，只有打开查看器期间才定期读取。 */
  function diagnostics() {
    const { state: entries, error, executeImmediate: reload } = useAsyncState(
      () => invoke<string[]>("application_logs"), [], { resetOnExecute: false },
    );
    useIntervalFn(reload, 3000);

    /** 应用日志没有网站变更通知，清理后立即重新读取文件。 */
    async function clear() {
      await invoke("clear_application_logs");
      await reload();
    }

    return { entries, error, reload, clear };
  }

  /** 只导出查看器筛选后的行。取消文件选择时返回 false。 */
  function exportLog(lines: string[]) {
    return invoke<boolean>("export_log", { lines });
  }

  return { siteHistory, diagnostics, exportLog, notifyHistory: historyChanged.trigger };
});
