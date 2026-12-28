import { defineStore } from "pinia";
import { computed, ref, shallowRef } from "vue";
import type { Imported } from "@/features/sites/types";
import type { Metric } from "@/features/statistics/metrics";

/** 右侧面板可直接定位的网站管理分区。 */
export const detailTabs = ["overview", "settings", "traffic", "logs"] as const;
/** 可从快捷菜单直接进入的详情页签。 */
type DetailTab = typeof detailTabs[number];

/** 网站详情和全站统计共用一个抽屉，避免叠加两层操作面板。 */
interface Drawer {
  /** 全站统计不指定网站。 */
  siteId?: string;
  /** 初始分区。 */
  tab: DetailTab;
  /** 由工作台上的统计卡决定默认指标。 */
  metric: Metric;
}

/** 从标题栏或页面按钮展开的弹窗。 */
export type DialogEntry = "add" | "search" | "updates";
export type DialogTarget = DialogEntry | "categories" | "diagnostics";
/** 添加结果和网站预览在原面板内切换，仅保存当前网站的标识。 */
type Dialog =
  | { kind: DialogTarget }
  | { kind: "added"; name: string; created: boolean }
  | { kind: "preview"; siteId: string };

/** 管理跨页面的弹层，避免托盘和快捷键覆盖正在编辑的内容。 */
export const useSitePanelsStore = defineStore("sitePanels", () => {
  /** 一个窗口只维护一个活动弹窗，切换内容时复用遮罩和焦点范围。 */
  const dialog = shallowRef<Dialog | null>(null);
  /** 全站统计与网站管理共用的抽屉。 */
  const drawer = ref<Drawer | null>(null);
  /** 托盘菜单和键盘快捷键使用相同的启用条件。 */
  const canOpenDialog = computed(() => !dialog.value && !drawer.value);

  /** 仅在没有其他弹层时接受从外部进入的操作。 */
  function showDialog(kind: DialogTarget) {
    if (canOpenDialog.value) dialog.value = { kind };
  }

  /** 表单关闭后才返回的导入结果不打断当前操作。 */
  function showImportResult({ site, created }: Imported) {
    if (dialog.value?.kind === "add") dialog.value = { kind: "added", name: site.name, created };
  }

  /** 快照预览不启动网站，也不更新最近使用。 */
  function preview(siteId: string) {
    dialog.value = { kind: "preview", siteId };
  }

  /** 从名称、菜单或统计卡进入同一份站点信息。 */
  function details(siteId?: string, tab: DetailTab = "overview", metric: Metric = "visitors") {
    drawer.value = { siteId, tab, metric };
  }

  return { dialog, drawer, canOpenDialog, showDialog, showImportResult, preview, details };
});
