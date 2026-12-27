import { invoke } from "@tauri-apps/api/core";
import { useAsyncState } from "@vueuse/core";
import { defineStore } from "pinia";
import { computed, shallowRef, watch } from "vue";
import { uncategorized, type CategoryDraft } from "@/features/categories/model";
import { siteAddress } from "@/features/sites/format";
import type { Imported, ImportSite, Project, Site, SiteSettingsDraft, Snapshot } from "@/features/sites/types";
import { explain } from "@/lib/issues";
import { useDesktopStore } from "@/stores/desktop";
import { useNoticeStore } from "@/stores/notice";

/** 网站和分类的只读快照。桌面、托盘及 AI 变更后统一从原生端同步。 */
export const useSitesStore = defineStore("sites", () => {
  /** 订阅可用时由原生变更统一刷新，避免同一笔写入再读一次。 */
  const shell = useDesktopStore();
  /** VueUse 仅采纳最后一次请求的快照，刷新和读取失败期间保留当前网站。 */
  const { state: snapshot, error, executeImmediate: reload } = useAsyncState(
    () => invoke<Snapshot>("library_snapshot"), null, { immediate: false, resetOnExecute: false },
  );
  /** 首次读取完成后展示网站或重试入口。 */
  const ready = computed(() => snapshot.value !== null || !!error.value);
  /** 保留错误码，切换语言时重新翻译。 */
  const problem = computed(() => error.value ? explain(error.value) : "");
  /** 没有独立表单的快捷操作在全局提示失败。 */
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
  const savedFavorites = computed(() => items.value
    .filter(site => site.favoriteOrder !== null)
    .sort((a, b) => a.favoriteOrder! - b.favoriteOrder!)
    .map(site => site.id));
  /** 连续调序时，较早的快照不能覆盖用户最新一次拖放。 */
  const favoriteIds = computed(() => pendingFavorites.value ?? savedFavorites.value);
  /** 网站删除后不再显示在收藏区。 */
  const favorites = computed(() => favoriteIds.value.flatMap(id => byId.value.get(id) ?? []));

  watch(savedFavorites, ids => {
    // 收藏与移除通知可能合并，已经移除的网站不会再出现在确认快照中。
    const pending = pendingFavorites.value?.filter(id => byId.value.has(id));
    if (pending?.length === ids.length && ids.every((id, i) => id === pending[i])) pendingFavorites.value = undefined;
  });

  /** 变更通知可能先于命令返回。仅在未订阅时由写入方主动拉取快照。 */
  async function save<T>(request: Promise<T>) {
    const result = await request;
    if (!shell.listening) await reload();
    return result;
  }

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

  /** 串行保存可见顺序，写入失败时只回滚尚未被下一次拖放替代的预览。 */
  function setFavorites(ids: string[]) {
    pendingFavorites.value = ids;
    savingFavorites = savingFavorites.then(async () => {
      try {
        await save(invoke("save_favorites", { ids }));
      } catch (cause) {
        if (pendingFavorites.value === ids) pendingFavorites.value = undefined;
        notice.report(cause);
      }
    });
    return savingFavorites;
  }

  /** 新收藏排在首位，取消收藏保留其余顺序。 */
  function toggleFavorite(id: string) {
    return setFavorites(isFavorite(id)
      ? favoriteIds.value.filter(item => item !== id)
      : [id, ...favoriteIds.value]);
  }

  /** 拖放和键盘移动共用可见顺序，指针落到列表外时不提交。 */
  function movedIds(items: { id: string }[], from: number, to: number) {
    if (from === to || !items[from] || !items[to]) return;
    const ids = items.map(item => item.id);
    const [id] = ids.splice(from, 1);
    ids.splice(to, 0, id);
    return ids;
  }

  /** 收藏按用户当前看到的顺序移动。 */
  function moveFavorite(from: number, to: number) {
    const ids = movedIds(favorites.value, from, to);
    if (ids) return setFavorites(ids);
  }

  /** 分类排序只提交真实分类，不包含虚拟的未分类项。 */
  function moveCategory(from: number, to: number) {
    const ids = movedIds(categories.value, from, to);
    if (ids) return save(invoke<void>("reorder_categories", { ids }));
  }

  /** 创建或修改分类，网站和分类在同一份快照中更新。 */
  function saveCategory(input: CategoryDraft) {
    return save(invoke<void>("save_category", { input }));
  }

  /** 删除分类只解除网站关联。 */
  function removeCategory(id: string) {
    return save(invoke<void>("remove_category", { id }));
  }

  /** 原生对话框取消时返回空值，表单保留原始输入。 */
  function chooseProject(scope: Project["scope"]) {
    return invoke<string | null>("choose_project", { scope });
  }

  /** 只读检查指定入口，不登记网站或扩大访问范围。 */
  function inspectProject(path: string) {
    return invoke<Project>("inspect_project", { path });
  }

  /** 登记后返回实际保存的名称，重复导入不修改原记录。 */
  function add(input: ImportSite) {
    return save(invoke<Imported>("import_site", { input }));
  }

  /** 仅提交可编辑字段。 */
  function updateSettings(input: SiteSettingsDraft) {
    return save(invoke<void>("update_site", { input }));
  }

  /** 仅在后端确认移除后更新列表。 */
  function remove(id: string) {
    return save(invoke<void>("remove_site", { id }));
  }

  /** 卡片和详情可能同时等待同一张图，只共享读取中的请求。 */
  const loadingCovers = new Map<string, Promise<Blob>>();

  /** 按版本区分并发截图，读取完成或失败后释放，图片地址由组件管理。 */
  async function readCover({ id, cover }: Pick<Site, "id" | "cover">) {
    if (cover === null) return;
    const key = `${id}:${cover}`;
    const loading = loadingCovers.get(key);
    if (loading) return loading;
    const image = invoke<ArrayBuffer>("read_cover", { id })
      .then(bytes => new Blob([bytes], { type: "image/webp" }))
      .finally(() => loadingCovers.delete(key));
    loadingCovers.set(key, image);
    return image;
  }

  /** 截图由后台排队，完成后通过封面通知更新版本。 */
  function refreshCover(id: string) {
    return invoke<void>("refresh_cover", { id }).catch(notice.report);
  }

  /** 只按登记 ID 定位入口，避免向界面开放任意路径。 */
  function openFolder(id: string) {
    return invoke<void>("open_site_folder", { id }).catch(notice.report);
  }

  return {
    ready, problem, reload, items, byId, categories, category, choices, running, recent,
    favorites, search, isFavorite, toggleFavorite, moveFavorite, moveCategory, saveCategory, removeCategory,
    chooseProject, inspectProject, add, updateSettings, remove, readCover, refreshCover, openFolder,
  };
});
