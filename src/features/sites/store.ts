/** @file 两个页面共用的网站数据和操作。弹窗、抽屉与焦点由界面层管理。 */
import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { siteAddress, siteName } from "@/features/sites/format";
import type { SiteSettingsDraft } from "@/features/sites/types";
import { createPreviewLibrary, createPreviewSite, startPreview, stopPreview } from "@/mocks/sites";

/** 以网站 ID 关联收藏与当前记录，刷新网站对象时保留独立的收藏顺序。 */
export const useSitesStore = defineStore("sites", () => {
  const initial = createPreviewLibrary();
  /** 当前网站快照，最近使用的排在前面。 */
  const items = ref(initial.sites);
  /** 每份配置、运行状态和统计数据都从同一条记录读取。 */
  const byId = computed(() => new Map(items.value.map(site => [site.id, site])));
  /** 两个页面共用的运行中列表。 */
  const running = computed(() => items.value.filter(site => site.startedAt));
  /** 收藏顺序不随启动网站而变化。 */
  const favoriteIds = ref(initial.favoriteIds);
  /** 只展示当前网站库仍然包含的收藏。 */
  const favorites = computed(() => favoriteIds.value.flatMap(id => byId.value.get(id) ?? []));
  /** 删除后添加仍使用不同的预览标识。 */
  let nextId = 1;

  /** 标题栏和网站库按名称或本机地址搜索，每次查询只处理一次关键词。 */
  function search(keyword: string) {
    const query = keyword.trim().toLowerCase();
    if (!query) return items.value;
    return items.value.filter(site =>
      siteName(site).toLowerCase().includes(query) || siteAddress(site).includes(query),
    );
  }

  /** 卡片、菜单和详情共用同一收藏判断。 */
  function isFavorite(id: string) {
    return favoriteIds.value.includes(id);
  }

  /** 加入收藏时排在最前方，取消时只移除对应 ID。 */
  function toggleFavorite(id: string) {
    const index = favoriteIds.value.indexOf(id);
    if (index < 0) favoriteIds.value.unshift(id);
    else favoriteIds.value.splice(index, 1);
  }

  /** 拖动和键盘调序使用同一组可见索引，移动后保留网站数据。 */
  function moveFavorite(from: number, to: number) {
    if (from === to || to < 0 || to >= favorites.value.length) return;
    const ids = favorites.value.map(site => site.id);
    const [id] = ids.splice(from, 1);
    ids.splice(to, 0, id);
    favoriteIds.value = ids;
  }

  /** 仅添加到本次会话，不写入项目目录。 */
  function add(name: string, folder: string) {
    items.value.unshift(createPreviewSite(nextId++, name, folder));
  }

  /** 保存编辑草稿，端口变化时清除上次冲突，未改名的示例继续跟随界面语言。 */
  function updateSettings(id: string, draft: SiteSettingsDraft) {
    const site = byId.value.get(id);
    if (!site) return;
    const name = draft.name.trim();
    if (draft.port !== site.port) site.failedPort = undefined;
    Object.assign(site, draft, {
      name: name === siteName(site) ? site.name : name,
      folder: draft.folder.trim(),
      command: draft.type === "HTML" ? "" : draft.command.trim(),
    });
  }

  /** 仅改变预览内的共享状态，不开启实际网络访问。 */
  function setSharing(id: string, shared: boolean) {
    const site = byId.value.get(id);
    if (site) site.shared = shared;
  }

  /** 已运行时沿用原计时，启动失败时不移到最近使用的首位。 */
  function start(id: string) {
    const site = byId.value.get(id);
    if (!site) return;
    const now = Date.now();
    if (!site.startedAt) {
      startPreview(site, running.value, now);
      if (site.failedPort !== undefined) return;
    }
    site.lastUsed = now;
    items.value = [site, ...items.value.filter(item => item.id !== id)];
  }

  /** 停止当前运行，保留日志和最近使用时间。 */
  function stop(id: string) {
    const site = byId.value.get(id);
    if (site) stopPreview(site);
  }

  /** 重启沿用停止与启动的规则。 */
  function restart(id: string) {
    stop(id);
    start(id);
  }

  /** 同步移除网站及其收藏，保留原项目文件。 */
  function remove(id: string) {
    items.value = items.value.filter(item => item.id !== id);
    favoriteIds.value = favoriteIds.value.filter(item => item !== id);
  }

  return {
    items, byId, running, favoriteIds, favorites, search, isFavorite, toggleFavorite, moveFavorite,
    add, updateSettings, setSharing, start, stop, restart, remove,
  };
});
