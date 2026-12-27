import { useDebounceFn, useEventListener, useNow } from "@vueuse/core";
import { onScopeDispose, watch } from "vue";
import { useLogsStore } from "@/features/logs/store";
import { useSitesStore } from "@/features/sites/store";
import { useTrafficStore } from "@/features/statistics/store";
import { desktop } from "@/lib/desktop";
import { useDesktopStore } from "@/stores/desktop";
import { useNoticeStore } from "@/stores/notice";

/** 在应用根组件分派变更，切换页面时不重新订阅或创建定时器。 */
export function useLibrarySync() {
  if (!desktop) return;
  const shell = useDesktopStore();
  const sites = useSitesStore();
  const traffic = useTrafficStore();
  const logs = useLogsStore();
  const notice = useNoticeStore();
  // 停止并移除会连续产生多个状态，合并相邻通知，持续变化时仍定期刷新。
  const refresh = useDebounceFn(sites.reload, 32, { maxWait: 80 });
  const count = useDebounceFn(traffic.reload, 100, { maxWait: 300 });
  const now = useNow({ interval: 30000 });

  /** 首次进入和窗口唤醒时补齐可能错过的变更。 */
  function sync() {
    refresh.cancel();
    count.cancel();
    void sites.reload();
    void traffic.reload();
  }

  void shell.watchLibrary(kind => {
    if (kind === "sites" || kind === "cover") void refresh();
    if (kind === "traffic") void count();
    if (kind === "history") void logs.notifyHistory();
    if (kind === "storageWarning") notice.report({ code: "PARTIAL_WRITE" });
  }, sync);
  onScopeDispose(() => {
    refresh.cancel();
    count.cancel();
  });
  useEventListener(window, "focus", sync);
  watch(() => now.value.toDateString(), () => { void count(); });
  // 移除网站同时清理其统计，界面不能继续累加被删站点。
  watch(() => sites.items.length, (next, old) => { if (next < old) void count(); });
}
