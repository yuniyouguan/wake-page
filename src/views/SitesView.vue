<script setup lang="ts">
/** @file 我的网站。筛选和排序仅影响当前视图，保留工作台最近使用的顺序。 */
import { Check, ChevronDown, ChevronLeft, ChevronRight, LayoutGrid, List } from "@lucide/vue";
import { DropdownMenuItem, RadioGroupItem, RadioGroupRoot, Separator } from "reka-ui";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import AddSiteButton from "@/components/AddSiteButton.vue";
import AppMenu from "@/components/AppMenu.vue";
import SelectionPill from "@/components/SelectionPill.vue";
import SiteEntry from "@/components/SiteEntry.vue";
import { useSiteCapacity } from "@/composables/useSiteCapacity";
import { siteName, useSitesStore } from "@/stores/sites";

/** 网站名称的排序规则使用当前语言。 */
const { t, locale } = useI18n();
/** 共享网站库。 */
const sites = useSitesStore();
/** 状态筛选项的数量基于整个网站库。 */
const counts = computed(() => ({
  all: sites.sites.length,
  running: sites.running.length,
  stopped: sites.sites.length - sites.running.length,
}));
/** 当前运行状态筛选。 */
const filter = ref<keyof typeof counts.value>("all");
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
const heading = ref<HTMLElement>();

/** 在筛选后的副本上排序，不修改共享数组。 */
const results = computed(() => {
  const matches = sites.sites.filter(site =>
    filter.value === "all" || site.running === (filter.value === "running"),
  );
  if (order.value === "name") {
    matches.sort((a, b) => siteName(a).localeCompare(siteName(b), locale.value));
  } else if (order.value === "views") {
    matches.sort((a, b) => b.views - a.views);
  }
  return matches;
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
watch([filter, order], () => { page.value = 1; });
watch(() => sites.sites.length, () => {
  filter.value = "all";
  order.value = "recent";
  page.value = 1;
});
watch(page, () => heading.value?.scrollIntoView({ block: "start" }), { flush: "post" });
</script>

<template>
  <div ref="heading" class="page-heading">
    <h1>{{ t("nav.sites") }}</h1>
    <AddSiteButton />
  </div>
  <div class="toolbar">
    <RadioGroupRoot
      v-model="filter" class="segments filters" orientation="horizontal" :aria-label="t('sites.filter')"
    >
      <SelectionPill :value="filter" />
      <RadioGroupItem v-for="(count, status) in counts" :key="status" :value="status">
        {{ t("sites." + status) }} <span>{{ count }}</span>
      </RadioGroupItem>
    </RadioGroupRoot>

    <div class="tools">
      <AppMenu>
        <template #trigger>
          <button class="text-action" :title="t('sites.sort')">
            {{ t("sites." + order) }} <ChevronDown />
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
      <SiteEntry v-for="site in visibleSites" :key="site.id" :site="site" :view="view" />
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
    <p>{{ t("sites.empty") }}</p>
    <button class="text-action" @click="filter = 'all'">{{ t("sites.clear") }}</button>
  </div>
</template>

<style scoped>
.page-heading { scroll-margin-top: var(--card-gap); }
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
</style>
