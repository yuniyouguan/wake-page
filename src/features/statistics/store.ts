import { invoke } from "@tauri-apps/api/core";
import { useAsyncState } from "@vueuse/core";
import { defineStore } from "pinia";
import { computed } from "vue";
import type { Daily } from "@/features/statistics/metrics";
import { useNoticeStore } from "@/stores/notice";

/** 统计更新不重新请求网站列表或封面。 */
export const useTrafficStore = defineStore("traffic", () => {
  /** 刷新失败时保留上次的统计，避免因辅助信息缺失阻断托管。 */
  const notice = useNoticeStore();
  /** 启动、访问、跨日和窗口恢复时读取最近三十天的汇总。 */
  const { state: rows, executeImmediate: reload } = useAsyncState(
    () => invoke<Daily[]>("daily_traffic"), [], { immediate: false, resetOnExecute: false, onError: notice.report },
  );
  /** 排序只需要今天的汇总。 */
  const today = computed(() => new Map(rows.value.filter(day => !day.daysAgo).map(day => [day.siteId, day])));

  return { rows, today, reload };
});
