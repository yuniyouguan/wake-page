import { invoke } from "@tauri-apps/api/core";
import { useAsyncState } from "@vueuse/core";
import { defineStore } from "pinia";
import { computed, shallowRef } from "vue";
import { uncategorized } from "@/features/categories/model";
import { siteAddress } from "@/features/sites/format";
import type { Imported, ImportSite, SiteSettingsDraft, Snapshot } from "@/features/sites/types";
import { explain } from "@/lib/issues";
import { useNoticeStore } from "@/stores/notice";

/** 网站和分类的只读快照。桌面、托盘及 AI 变更后统一从原生端同步。 */
export const useSitesStore = defineStore("sites", () => {
  /** VueUse 仅采纳最后一次请求的快照，刷新和读取失败期间保留当前网站。 */
  const { state: snapshot, error, executeImmediate: reload } = useAsyncState(
    () => invoke<Snapshot>("library_snapshot"), null, { immediate: false, resetOnExecute: false },
  );
  /** 首次读取完成后展示网站或重试入口。 */
  const ready = computed(() => snapshot.value !== null || !!error.value);
  /** 保留错误码，切换语言时重新翻译。 */
  const problem = computed(() => error.value ? explain(error.value) : "");
  /** 通知收藏操作的失败。 */
  const notice = useNoticeStore();
  /** 入口排序来自原生查询。 */
  const items = computed(() => snapshot.value?.sites ?? []);
  /** 修改与预览只持有 ID，重新读取时指向同一网站的新记录。 */
  const byId = computed(() => new Map(items.value.map(site => [site.id, site])));
  /** 按用户顺序显示的分类。 */
  const categories = computed(() => snapshot.value?.categories ?? []);
  /** 表单可选择未分类，分类管理只编辑实际记录。 */
  const choices = computed(() => [...categories.value, uncategorized]);
  /** 只统计实际就绪的服务。 */
  const running = computed(() => items.value.filter(site => site.status === "running"));
  /** 仅曾经成功交给浏览器打开的网站属于最近使用。 */
  const recent = computed(() => items.value.filter(site => site.lastUsed !== null));
  /** 拖动后立即反映顺序，成功读回或失败回滚后清除。 */
  const pendingFavorites = shallowRef<string[]>();
  /** 高频调序时串行写入，避免旧顺序后到。 */
  let savingFavorites = Promise.resolve();
  /** 以已保存的顺序为基准，允许 0 表示首项。 */
  const favoriteIds = computed(() => pendingFavorites.value ?? items.value
    .filter(site => site.favoriteOrder !== null)
    .sort((a, b) => a.favoriteOrder! - b.favoriteOrder!)
    .map(site => site.id));
  /** 网站删除后不再显示在收藏区。 */
  const favorites = computed(() => favoriteIds.value.flatMap(id => byId.value.get(id) ?? []));

  /** 按显示名或保留的本机地址搜索。 */
  function search(keyword: string) {
    const query = keyword.trim().toLowerCase();
    if (!query) return items.value;
    return items.value.filter(site =>
      site.name.toLowerCase().includes(query) || siteAddress(site).includes(query),
    );
  }

  /** 分类移除后自动回到未分类。 */
  function category(id: string) {
    return categories.value.find(item => item.id === id) ?? uncategorized;
  }

  /** 菜单、收藏按钮与详情页共享同一判断。 */
  function isFavorite(id: string) {
    return favoriteIds.value.includes(id);
  }

  /** 后续操作基于当前可见顺序计算，只在最后一次写入后回读数据库。 */
  function setFavorites(ids: string[]) {
    pendingFavorites.value = ids;
    savingFavorites = savingFavorites.then(async () => {
      await invoke("save_favorites", { ids }).catch(notice.report);
      if (pendingFavorites.value !== ids) return;
      await reload();
      if (pendingFavorites.value === ids) pendingFavorites.value = undefined;
    });
    return savingFavorites;
  }

  /** 新收藏排在首位，取消收藏保留其余顺序。 */
  function toggleFavorite(id: string) {
    return setFavorites(isFavorite(id)
      ? favoriteIds.value.filter(item => item !== id)
      : [id, ...favoriteIds.value]);
  }

  /** 指针拖放和键盘移动使用相同的可见索引。 */
  function moveFavorite(from: number, to: number) {
    if (from === to || !favorites.value[from] || !favorites.value[to]) return;
    const ids = favorites.value.map(site => site.id);
    const [id] = ids.splice(from, 1);
    ids.splice(to, 0, id);
    return setFavorites(ids);
  }

  /** 登记后返回实际保存的名称，重复导入不修改原记录。 */
  async function add(input: ImportSite) {
    const saved = await invoke<Imported>("import_site", { input });
    await reload();
    return saved;
  }

  /** 仅提交可编辑字段。 */
  async function updateSettings(input: SiteSettingsDraft) {
    await invoke("update_site", { input });
    await reload();
  }

  /** 仅在后端确认移除后更新列表。 */
  async function remove(id: string) {
    await invoke("remove_site", { id });
    await reload();
  }

  return {
    ready, problem, reload, items, byId, categories, category, choices, running, recent,
    favorites, search, isFavorite, toggleFavorite, moveFavorite, add, updateSettings, remove,
  };
});
