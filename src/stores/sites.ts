import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { i18n } from "@/i18n";
import { defaultCommands, exampleSites, startLogs, type Site } from "@/lib/siteExamples";

export type { Site };

/** 访问趋势图可选的统计口径。 */
export const trafficMetrics = ["visitors", "views"] as const;
/** 统计卡与趋势图共用指标类型。 */
export type Metric = typeof trafficMetrics[number];

/** 右侧面板可直接定位的网站管理分区。 */
export const detailTabs = ["overview", "settings", "traffic", "logs"] as const;
/** 可从快捷菜单直接进入的详情页签。 */
type DetailTab = typeof detailTabs[number];

/** 网站详情和全站统计共用一个抽屉，避免叠加两层操作面板。 */
interface Drawer {
  /** 全站统计不指定网站。 */
  site?: Site;
  /** 初始分区。 */
  tab: DetailTab;
  /** 由工作台上的统计卡决定默认指标。 */
  metric: Metric;
  /** 仅从局域网菜单进入时，将焦点移到概览中的共享开关。 */
  focusSharing: boolean;
}

/** 切换语言时仅翻译示例名称，保留用户输入的原文。 */
export function siteName(site: Site): string {
  return site.name ?? i18n.global.t(`samples.${site.id}`);
}

/** 列表展示、搜索和复制链接时使用同一地址。 */
export function siteAddress(site: Site) {
  return `localhost:${site.port}`;
}

/** 以当前操作作为弹窗状态，预览时直接携带对应的网站。 */
type SiteDialog = "add" | "added" | "search" | Site | null;

/** 工作台和网站库共享当前会话内的预览数据，刷新后恢复初始示例。 */
export const useSitesStore = defineStore("sites", () => {
  /** 最近使用的网站排在前面。 */
  const sites = ref(exampleSites());
  /** 删除后添加仍使用不同的标识。 */
  let nextId = 1;
  /** 两个页面共用的运行中列表。 */
  const running = computed(() => sites.value.filter(site => site.startedAt));
  /** 收藏顺序独立于最近使用顺序，引用同一批站点。 */
  const favorites = ref(sites.value.filter(site => ["ledger", "compress", "focus", "notes"].includes(site.id)));
  /** 当前打开的弹窗。 */
  const dialog = ref<SiteDialog>(null);
  /** 当前打开的管理抽屉。 */
  const drawer = ref<Drawer | null>(null);
  /** 快捷键和托盘都不能覆盖正在编辑的表单或在抽屉上叠加弹窗。 */
  const canOpenDialog = computed(() => !dialog.value && !drawer.value);

  /** 标题栏和网站库按名称或本机地址搜索，每次查询只处理一次关键词。 */
  function search(keyword: string) {
    const query = keyword.trim().toLowerCase();
    if (!query) return sites.value;
    return sites.value.filter(site =>
      siteName(site).toLowerCase().includes(query) || siteAddress(site).includes(query),
    );
  }

  /** 从名称、菜单或统计卡进入同一份站点信息。 */
  function details(site?: Site, section: DetailTab | "sharing" = "overview", metric: Metric = "visitors") {
    const focusSharing = section === "sharing";
    drawer.value = { site, tab: focusSharing ? "overview" : section, metric, focusSharing };
  }

  /** 加入收藏时排在最前方，立即出现在工作台。 */
  function toggleFavorite(site: Site) {
    const index = favorites.value.indexOf(site);
    if (index < 0) favorites.value.unshift(site);
    else favorites.value.splice(index, 1);
  }

  /** 仅在内存中预演添加流程，不读取文件或启动进程。 */
  function add(name: string, folder: string) {
    const index = nextId++;
    sites.value.unshift({
      id: `local-${index}`, name, folder, port: 5200 + index,
      type: "HTML", category: "other", command: defaultCommands.HTML, openMode: "browser", shared: false,
      visitors: 0, views: 0, logs: [],
    });
    // 数据先写入当前会话，表单再原位显示添加结果。
    dialog.value = "added";
  }

  /** 已运行时沿用原进程。启动成功后统一更新最近使用，失败时保留冲突端口供重试。 */
  function start(site: Site) {
    const now = Date.now();
    if (!site.startedAt) {
      const busy = running.value.some(item => item.port === site.port);
      site.logs.push(...startLogs(site, now, busy));
      site.failedPort = busy ? site.port : undefined;
      if (busy) return;
      site.startedAt = now;
    }
    site.lastUsed = now;
    sites.value = [site, ...sites.value.filter(item => item !== site)];
  }

  /** 停止或重启时结束本次计时并记录输出。 */
  function stop(site: Site) {
    site.logs.push({ time: Date.now(), event: "stop", value: site.port });
    site.startedAt = undefined;
  }

  /** 保留原日志，重新计算运行时长。 */
  function restart(site: Site) {
    stop(site);
    start(site);
  }

  /** 打开运行中的站点不会重置它的启动时间。 */
  function open(site: Site) {
    start(site);
    dialog.value = site;
  }

  /** 从当前会话移除网站及其收藏，保留原项目文件。 */
  function remove(site: Site) {
    drawer.value = null;
    sites.value = sites.value.filter(item => item !== site);
    favorites.value = favorites.value.filter(item => item !== site);
  }

  return {
    sites, running, favorites, dialog, drawer, canOpenDialog, search, details, toggleFavorite,
    add, start, stop, restart, open, remove,
  };
});
