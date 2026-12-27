import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { useSitesStore } from "@/features/sites/store";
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
  /** 仅从局域网菜单进入时，将焦点移到概览中的共享开关。 */
  focusSharing: boolean;
}

/** 标题栏、托盘和页面按钮可以直接开启的弹窗。 */
export type DialogEntry = "add" | "search";
/** 添加结果和网站预览在原面板内切换，仅保存当前网站的标识。 */
type SiteDialog = DialogEntry | "added" | { siteId: string } | null;

/** 管理跨页面的弹层，避免托盘和快捷键覆盖正在编辑的内容。 */
export const useSitePanelsStore = defineStore("sitePanels", () => {
  /** 搜索、添加、完成提示和预览共用的弹窗。 */
  const dialog = ref<SiteDialog>(null);
  /** 全站统计与网站管理共用的抽屉。 */
  const drawer = ref<Drawer | null>(null);
  /** 托盘菜单和键盘快捷键使用相同的启用条件。 */
  const canOpenDialog = computed(() => !dialog.value && !drawer.value);

  /** 仅在没有其他弹层时接受从外部进入的操作。 */
  function showDialog(entry: DialogEntry) {
    if (canOpenDialog.value) dialog.value = entry;
  }

  /** 快照预览不启动网站，也不更新最近使用。 */
  function preview(siteId: string) {
    dialog.value = { siteId };
  }

  /** 从卡片或搜索打开网站，启动结果与端口冲突都在同一个预览中展示。 */
  function open(siteId: string) {
    useSitesStore().start(siteId);
    preview(siteId);
  }

  /** 从名称、菜单或统计卡进入同一份站点信息。 */
  function details(siteId?: string, section: DetailTab | "sharing" = "overview", metric: Metric = "visitors") {
    const focusSharing = section === "sharing";
    drawer.value = { siteId, tab: focusSharing ? "overview" : section, metric, focusSharing };
  }

  return { dialog, drawer, canOpenDialog, showDialog, preview, open, details };
});
