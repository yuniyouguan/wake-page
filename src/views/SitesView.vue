<script setup lang="ts">
/** @file 我的网站。筛选和排序仅影响当前视图，保留工作台最近使用的顺序。 */
import { ArrowDownWideNarrow, Check, ChevronDown, ChevronLeft, ChevronRight, LayoutGrid, List, Search, X } from "@lucide/vue";
import { useNow } from "@vueuse/core";
import { DropdownMenuItem, RadioGroupItem, RadioGroupRoot, Separator } from "reka-ui";
import { computed, ref, useTemplateRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import { useRoute } from "vue-router";
import AppMenu from "@/components/common/AppMenu.vue";
import SelectionPill from "@/components/common/SelectionPill.vue";
import AddSiteButton from "@/features/sites/components/AddSiteButton.vue";
import SiteEntry from "@/features/sites/components/SiteEntry.vue";
import { useSiteCapacity } from "@/features/sites/composables/useSiteCapacity";
import { siteName } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import { categories, type Site } from "@/features/sites/types";

/** 网站名称的排序规则使用当前语言。 */
const { t, locale } = useI18n();
/** 共享网站库。 */
const sites = useSitesStore();
/** 工作台的统计卡可传入单站点范围和运行状态。 */
const route = useRoute();
/** 从工作台进入时按标识精确定位，输入查询后改为模糊匹配。 */
const scopeId = ref(typeof route.query.site === "string" ? route.query.site : undefined);
/** 刷新同一网站的数据后，筛选范围仍指向最新记录。 */
const scope = computed(() => scopeId.value ? sites.byId.get(scopeId.value) : undefined);
/** 管理页就地搜索，不影响全局快捷启动弹窗。 */
const keyword = ref("");
/** 单站点名称跟随重命名或语言切换。 */
const search = computed({
  get: () => scope.value ? siteName(scope.value) : keyword.value,
  set: (query: string) => { scopeId.value = undefined; keyword.value = query; },
});
/** “全部分类”只用于筛选，不能作为网站的实际分类。 */
const categoryOptions = ["all", ...categories] as const;
/** 状态、分类与关键词可以同时生效。 */
const category = ref<typeof categoryOptions[number]>("all");
/** 列表中的相对时间按分钟更新。 */
const now = useNow({ interval: 60000 });
/** 状态计数与列表直接使用同一组网站，启动失败的站点归入未运行。 */
const groups = computed(() => {
  const matches = scope.value ? [scope.value] : sites.search(keyword.value);
  const all = category.value === "all" ? matches : matches.filter(site => site.category === category.value);
  const running: Site[] = [];
  const stopped: Site[] = [];
  for (const site of all) {
    if (site.startedAt) running.push(site);
    else stopped.push(site);
  }
  return { all, running, stopped };
});
/** 当前运行状态筛选。 */
const filter = ref<keyof typeof groups.value>(route.query.status === "running" ? "running" : "all");
/** 可选的显示方式。 */
const views = { grid: LayoutGrid, list: List };
/** 切换视图时保留当前筛选和浏览位置。 */
const view = ref<keyof typeof views>("grid");
/** 排序菜单选项。 */
const orders = ["recent", "name", "views"] as const;
/** 默认按最近使用排列。 */
const order = ref<(typeof orders)[number]>("recent");
/** 网格按完整行分页，列表按可见条数分页。 */
const pageSize = useSiteCapacity();
/** 记录用户翻页时的第一项，连续缩放或切换视图时始终能看到它。 */
const anchor = ref(0);
/** 页码随可用容量变化，只有主动翻页时才重设浏览位置。 */
const page = computed({
  get: () => Math.floor(anchor.value / pageSize.value) + 1,
  set: (value: number) => { anchor.value = (value - 1) * pageSize.value; },
});
/** 翻页后将视口移回工具栏上方。 */
const heading = useTemplateRef("heading");

/** 在筛选后的副本上排序，不修改共享数组。 */
const results = computed(() => {
  const group = groups.value[filter.value];
  if (order.value === "recent") return group;
  const compare = order.value === "views"
    ? (a: Site, b: Site) => b.views - a.views
    : (a: Site, b: Site) => siteName(a).localeCompare(siteName(b), locale.value);
  return [...group].sort(compare);
});
/** 筛选结果对应的总页数。 */
const pageCount = computed(() => Math.ceil(results.value.length / pageSize.value));
/** 当前页的网站。 */
const visibleSites = computed(() => {
  const start = (page.value - 1) * pageSize.value;
  return results.value.slice(start, start + pageSize.value);
});

watch(() => results.value.length, count => {
  anchor.value = Math.min(anchor.value, Math.max(0, count - 1));
});
/** 清空筛选但保留用户选择的网格或列表视图。 */
function resetFilters() {
  search.value = "";
  category.value = "all";
  filter.value = "all";
}

watch([filter, order, category, search], () => { page.value = 1; });
watch(() => sites.items.length, (count, previous) => {
  if (count < previous) {
    if (scopeId.value && !scope.value) search.value = "";
    return;
  }
  resetFilters();
  order.value = "recent";
  page.value = 1;
});
watch(page, () => heading.value?.scrollIntoView({ block: "start" }), { flush: "post" });
</script>

<template>
  <div ref="heading" class="page-heading">
    <h1>{{ t("nav.sites") }} <span class="section-count">{{ sites.items.length }}</span></h1>
    <div class="library-search">
      <Search aria-hidden="true" />
      <input v-model="search" :aria-label="t('sites.search')" :placeholder="t('sites.search')" @keydown.esc="search = ''" />
      <button v-if="search" :aria-label="t('sites.resetSearch')" @click="search = ''"><X /></button>
    </div>
    <AddSiteButton />
  </div>
  <div class="toolbar">
    <RadioGroupRoot
      v-model="filter" class="segments filters" orientation="horizontal" :aria-label="t('sites.filter')"
    >
      <SelectionPill :value="filter" />
      <RadioGroupItem v-for="(group, status) in groups" :key="status" :value="status">
        {{ t("sites." + status) }} <span>{{ group.length }}</span>
      </RadioGroupItem>
    </RadioGroupRoot>

    <div class="tools">
      <AppMenu>
        <template #trigger>
          <button class="text-action" :class="{ selected: category !== 'all' }" :title="t('sites.category')">
            {{ t("categories." + category) }} <ChevronDown />
          </button>
        </template>
        <DropdownMenuItem v-for="item in categoryOptions" :key="item" @select="category = item">
          {{ t("categories." + item) }} <Check v-if="category === item" class="ml-auto" />
        </DropdownMenuItem>
      </AppMenu>
      <AppMenu>
        <template #trigger>
          <button class="text-action sort" :title="t('sites.sort')" :aria-label="t('sites.sort') + ' · ' + t('sites.' + order)">
            <ArrowDownWideNarrow /><span>{{ t("sites." + order) }}</span><ChevronDown />
          </button>
        </template>
        <DropdownMenuItem v-for="item in orders" :key="item" @select="order = item">
          {{ t("sites." + item) }} <Check v-if="order === item" class="ml-auto" />
        </DropdownMenuItem>
      </AppMenu>
      <Separator class="divider" orientation="vertical" decorative />
      <RadioGroupRoot
        v-model="view" class="segments views" orientation="horizontal" :aria-label="t('sites.view')"
      >
        <SelectionPill :value="view" />
        <RadioGroupItem
          v-for="(icon, mode) in views" :key="mode" :value="mode"
          :title="t('sites.' + mode)" :aria-label="t('sites.' + mode)"
        >
          <component :is="icon" />
        </RadioGroupItem>
      </RadioGroupRoot>
    </div>
  </div>

  <div v-if="results.length" ref="area" class="site-area">
    <div :key="view" ref="entries" :class="view === 'grid' ? 'site-grid' : 'surface site-list'">
      <div v-if="view === 'list'" class="library-row list-heading">
        <span>{{ t("sites.name") }}</span>
        <span class="entry-type">{{ t("sites.type") }}</span>
        <span>{{ t("sites.status") }}</span>
        <span class="entry-address">{{ t("sites.port") }}</span>
        <span class="last-used">{{ t("sites.lastUsed") }}</span>
        <span>{{ t("sites.actions") }}</span>
      </div>
      <SiteEntry v-for="site in visibleSites" :key="site.id" :site="site" :view="view" :now="now.getTime()" />
    </div>
    <footer ref="tail">
      <span aria-live="polite">{{ t("sites.total", { count: results.length }) }}</span>
      <nav v-if="pageCount > 1" :aria-label="t('sites.pages')">
        <button :disabled="page === 1" :aria-label="t('sites.prev')" @click="page--">
          <ChevronLeft />
        </button>
        <button
          v-for="index in pageCount" :key="index" :aria-label="t('sites.page', { page: index })"
          :aria-current="index === page ? 'page' : undefined" @click="page = index"
        >
          {{ index }}
        </button>
        <button :disabled="page === pageCount" :aria-label="t('sites.next')" @click="page++">
          <ChevronRight />
        </button>
      </nav>
    </footer>
  </div>
  <div v-else class="empty">
    <List aria-hidden="true" />
    <p>{{ t(sites.items.length ? "sites.empty" : "home.emptySites") }}</p>
    <button v-if="sites.items.length" class="text-action" @click="resetFilters">{{ t("sites.clear") }}</button>
  </div>
</template>

<style scoped>
.page-heading { scroll-margin-top: var(--card-gap); }
.page-heading h1 { white-space: nowrap; }
.library-search {
  display: flex;
  align-items: center;
  gap: 8px;
  width: clamp(180px, 22vw, 272px);
  min-width: 0;
  height: 32px;
  padding-inline: 10px 6px;
  margin-left: auto;
  border-radius: .55rem;
  background: color-mix(in srgb, var(--card) 76%, transparent);
  border: 1px solid var(--border);
  color: var(--muted-foreground);
  transition: box-shadow var(--motion-color), background-color var(--motion-color);
}
.library-search:focus-within { box-shadow: 0 0 0 2px var(--ring); background: var(--card); }
.library-search input { flex: 1; min-width: 0; color: var(--foreground); outline: none; font-size: .89rem; }
.library-search input::placeholder { color: var(--muted-foreground); }
.library-search button { padding: 3px; border-radius: 5px; }
.library-search button:hover { background: var(--hover); }
.selected { color: var(--highlight); }
.sort svg:first-child { display: none; }
.list-heading {
  min-height: 38px;
  border-bottom: 1px solid var(--border);
  font-size: .85rem;
  color: var(--muted-foreground);
  font-weight: 500;
}
.list-heading span:last-child { text-align: right; padding-right: 4px; }
.toolbar, .filters, .tools, .views, footer, nav { display: flex; align-items: center; }
.toolbar, footer { justify-content: space-between; flex-wrap: wrap; gap: .65rem; }
.toolbar { margin-block: 12px var(--card-gap); }
.filters { --pill-color: var(--selection); gap: 4px; font-size: .93rem; border-radius: 2rem; }
.filters button {
  display: flex;
  gap: 8px;
  padding: 0 12px;
  min-height: 32px;
  align-items: center;
  border-radius: 2rem;
  font-weight: 500;
  white-space: nowrap;
}
.filters button[data-state="unchecked"]:hover { background: var(--hover); }
.filters button[data-state="checked"] { color: var(--highlight); }
.tools { gap: 12px; margin-left: auto; }
.divider { width: 1px; height: 1.18rem; background: currentColor; opacity: .22; }
.views, nav { gap: 4px; }
.views { border-radius: .48rem; }
nav { flex-wrap: wrap; }
.views button, nav button {
  display: grid;
  place-items: center;
  border: 1px solid var(--border);
  background: color-mix(in srgb, var(--card) 60%, transparent);
  border-radius: .48rem;
  width: 32px;
  height: 32px;
}
.views svg { width: 1.14rem; height: 1.14rem; }
.views button[data-state="unchecked"]:hover, nav button:enabled:hover { background: var(--card); color: var(--highlight); }
.views button[data-state="checked"] { color: white; background: transparent; border-color: transparent; }
nav button[aria-current="page"],
nav button[aria-current="page"]:enabled:hover {
  background: var(--primary);
  color: white;
  border-color: transparent;
}
/* 统计行和翻页控件等高，避免刚好放得下一页时因控件显隐反复分页。 */
footer { padding-block: var(--card-gap) 16px; font-size: .88rem; }
footer span { line-height: 28px; }
footer span, .empty { color: var(--muted-foreground); }
nav button { width: 28px; height: 28px; border-radius: .46rem; }
nav button:disabled { opacity: .52; }
.empty { display: grid; justify-items: center; gap: .75rem; padding-block: 12vh; }
.empty svg { width: 2rem; height: 2rem; }
.empty button { color: var(--highlight); }
@media (max-width: 900px) {
  .filters button { padding-inline: 8px; }
  .tools { gap: 8px; }
}
@media (max-width: 760px) {
  .sort svg:first-child { display: block; rotate: none; }
  .sort span, .sort svg:last-child { display: none; }
  .filters button { font-size: .89rem; gap: 4px; }
  .tools { gap: 4px; }
  .tools .text-action { font-size: .88rem; }
}
@media (max-width: 510px) {
  .page-heading { flex-wrap: wrap; }
  .library-search { order: 3; width: 100%; }
}
</style>
