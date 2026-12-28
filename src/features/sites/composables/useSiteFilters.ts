import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import type { LocationQuery } from "vue-router";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";
import { useTrafficStore } from "@/features/statistics/store";

export const siteOrders = ["recent", "name", "views"] as const;
export type SiteOrder = (typeof siteOrders)[number];
export type SiteFilter = "all" | "running" | "stopped";
export type SiteView = "grid" | "list";

/** 工作台传入初始筛选，后续操作只改变本次网站库视图。 */
export function useSiteFilters(query: LocationQuery) {
  const { locale } = useI18n();
  const sites = useSitesStore();
  const traffic = useTrafficStore();
  /** 从工作台进入时按标识精确定位，输入查询后改为模糊匹配。 */
  const scopeId = ref(typeof query.site === "string" ? query.site : undefined);
  /** 刷新同一网站的数据后，筛选范围仍指向最新记录。 */
  const scope = computed(() => scopeId.value ? sites.byId.get(scopeId.value) : undefined);
  /** 管理页就地搜索，不影响全局快捷启动弹窗。 */
  const keyword = ref("");
  /** 单站点名称跟随重命名或语言切换。 */
  const search = computed({
    get: () => scope.value ? scope.value.name : keyword.value,
    set: (value: string) => { scopeId.value = undefined; keyword.value = value; },
  });
  /** 分类删除后解除已失效的筛选。 */
  const category = ref("all");
  watch(() => sites.choices, items => {
    if (!items.some(item => item.id === category.value)) category.value = "all";
  });
  /** 状态计数与列表直接使用同一组网站，启动失败的站点归入未运行。 */
  const groups = computed(() => {
    const matches = scope.value ? [scope.value] : sites.search(keyword.value);
    const all = category.value === "all" ? matches : matches.filter(site => site.category === category.value);
    const running: Site[] = [];
    const stopped: Site[] = [];
    for (const site of all) {
      if (site.live.status === "running") running.push(site);
      else stopped.push(site);
    }
    return { all, running, stopped };
  });
  const counts = computed(() => ({
    all: groups.value.all.length,
    running: groups.value.running.length,
    stopped: groups.value.stopped.length,
  }));
  const filter = ref<SiteFilter>(query.status === "running" ? "running" : "all");
  const order = ref<SiteOrder>("recent");
  /** 记录用户翻页时的第一项，连续缩放或切换视图时始终能看到它。 */
  const anchor = ref(0);

  /** 在筛选后的副本上排序，不修改共享数组。 */
  const results = computed(() => {
    const group = groups.value[filter.value];
    if (order.value === "recent") return group;
    const compare = order.value === "views"
      ? (a: Site, b: Site) => (traffic.today.get(b.id)?.views ?? 0) - (traffic.today.get(a.id)?.views ?? 0)
      : (a: Site, b: Site) => a.name.localeCompare(b.name, locale.value);
    return [...group].sort(compare);
  });
  /** 清空筛选但保留用户选择的网格或列表视图。 */
  function resetFilters() {
    search.value = "";
    category.value = "all";
    filter.value = "all";
  }

  watch([filter, order, category, search], () => { anchor.value = 0; });
  watch(() => sites.items.length, (count, previous) => {
    if (count < previous) {
      if (scopeId.value && !scope.value) search.value = "";
      return;
    }
    resetFilters();
    order.value = "recent";
    anchor.value = 0;
  });

  return { search, category, counts, filter, order, anchor, results, resetFilters };
}
