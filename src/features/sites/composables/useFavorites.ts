import { computed, shallowRef, watch, type ComputedRef } from "vue";
import type { Site } from "@/features/sites/types";
import { useNoticeStore } from "@/stores/notice";

/** 收藏预览与写入队列只在网站库 Store 内创建一次。原生快照始终是已保存顺序的来源。 */
export function useFavorites(
  byId: ComputedRef<ReadonlyMap<string, Site>>,
  persist: (ids: string[]) => Promise<void>,
) {
  const notice = useNoticeStore();
  /** 拖动后立即反映顺序，成功读回或失败回滚后清除。 */
  const pendingFavorites = shallowRef<string[]>();
  /** 高频调序时串行写入，避免旧顺序后到。 */
  let savingFavorites = Promise.resolve();
  /** 以已保存的顺序为基准，允许 0 表示首项。 */
  const savedFavorites = computed(() => [...byId.value.values()]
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

  /** 菜单、收藏按钮与详情页共享同一判断。 */
  function isFavorite(id: string) {
    return favoriteIds.value.includes(id);
  }

  /** 串行保存可见顺序，写入失败时只回滚尚未被下一次拖放替代的预览。 */
  function setFavorites(ids: string[]) {
    pendingFavorites.value = ids;
    savingFavorites = savingFavorites.then(async () => {
      try {
        await persist(ids);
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

  return { favorites, isFavorite, toggleFavorite, setFavorites };
}
