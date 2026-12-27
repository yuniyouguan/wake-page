import { useEventListener, useNow, useThrottleFn } from "@vueuse/core";
import { onUnmounted, watch } from "vue";
import { useI18n } from "vue-i18n";
import { useSitesStore } from "@/features/sites/store";
import { useTrafficStore } from "@/features/statistics/store";
import { appWindow } from "@/lib/desktop";
import { useNoticeStore } from "@/stores/notice";

/** 事件只传递数据种类，避免窗口之间传递文件路径和日志正文。 */
export type Change = "sites" | "traffic" | "history" | "cover" | "storageWarning";

/** 应用启动时先订阅原生端变更，随后装载真实数据。纯浏览器不创建网站。 */
export function useLibrarySync() {
  if (!appWindow) return;
  const sites = useSitesStore();
  const traffic = useTrafficStore();
  const notice = useNoticeStore();
  const { t } = useI18n();
  const refresh = useThrottleFn(sites.reload, 80, true);
  const count = useThrottleFn(traffic.reload, 300, true);
  const now = useNow({ interval: 30000 });

  /** 高频浏览量事件不刷新卡片与收藏。 */
  const subscription = appWindow.listen<Change>("library-changed", ({ payload }) => {
    if (payload === "traffic") void count();
    if (payload === "cover" || payload === "sites") void refresh();
    if (payload === "storageWarning") notice.show(t("errors.PARTIAL_WRITE"), true);
  });

  /** 唤醒后同步错过的事件，保持当前筛选与视图。 */
  function sync() {
    void refresh();
    void count();
  }

  void subscription.then(sync, cause => {
    notice.report(cause);
    sync();
  });
  onUnmounted(() => { void subscription.then(unlisten => unlisten(), () => {}); });
  useEventListener(window, "focus", sync);
  watch(() => now.value.toDateString(), () => { void count(); });
  // 移除网站同时清理其统计，界面不能继续累加被删站点。
  watch(() => sites.items.length, (next, old) => { if (next < old) void count(); });
}
