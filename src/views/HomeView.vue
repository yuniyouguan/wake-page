<script setup lang="ts">
/** @file 工作台。快速切换网站统计、打开最近使用的网页或管理运行中的项目。 */
import { Check, ChevronDown, ChevronRight, CircleAlert, Clock3, FolderPlus, Star } from "@lucide/vue";
import { useNow } from "@vueuse/core";
import { DropdownMenuItem, RadioGroupItem, RadioGroupRoot } from "reka-ui";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { RouterLink, useRoute, useRouter } from "vue-router";
import AppMenu from "@/components/common/AppMenu.vue";
import SelectionPill from "@/components/common/SelectionPill.vue";
import AddSiteButton from "@/features/site-import/AddSiteButton.vue";
import SiteEntry from "@/features/sites/components/SiteEntry.vue";
import { usePointerOrder } from "@/composables/usePointerOrder";
import { useSiteCapacity } from "@/features/sites/composables/useSiteCapacity";
import LibraryEmpty from "@/features/sites/components/LibraryEmpty.vue";
import { useRuntimeStore } from "@/features/runtime/store";
import { explain } from "@/lib/issues";
import { useSitesStore } from "@/features/sites/store";
import OverviewStats from "@/features/statistics/OverviewStats.vue";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 工作台翻译。 */
const { t } = useI18n();
/** 当前路由中的统计范围。 */
const route = useRoute();
/** 切换统计范围时保留当前页面。 */
const router = useRouter();
/** 最近记录和运行列表共用网站库数据。 */
const sites = useSitesStore();
/** 失败后复用已经登记的配置重试。 */
const runtime = useRuntimeStore();
/** 端口冲突时直接进入该网站的配置。 */
const panels = useSitePanelsStore();
/** 先给运行列表留出位置，再用剩余空间展示最近使用的网站。 */
const capacity = useSiteCapacity();
/** 仅改变统计区，始终保留全部运行中项目的快捷控制。 */
const selected = computed(() => typeof route.query.site === "string" ? sites.byId.get(route.query.site) : undefined);
/** 首次添加后可以直接打开，未打开过的站点不会被算作最近使用。 */
const modes = { recent: Clock3, newest: FolderPlus, favorites: Star };
/** 只在当前页面保留用户选中的排序方式。 */
const mode = ref<keyof typeof modes>(sites.recent.length ? "recent" : "newest");
/** 按导入时间查看，保留原有使用顺序。 */
const newest = computed(() => [...sites.items].sort((a, b) => b.createdAt - a.createdAt));
/** 仅在收藏页显示并启用调序操作。 */
const showingFavorites = computed(() => mode.value === "favorites");
/** 收藏不截断，确保排在后面的收藏也能拖到前面。 */
const quickSites = computed(() => {
  if (showingFavorites.value) return sites.favorites;
  const list = mode.value === "recent" ? sites.recent : newest.value;
  return list.slice(0, capacity.value);
});
/** 收藏卡片支持按住拖动或用键盘左右调序。 */
const { begin, moving, move, target, offset } = usePointerOrder(sites.moveFavorite);
/** 所有运行行共用一个时钟。 */
const now = useNow({ interval: 1000 });
/** 失败的网站单独显示重试入口，不计入正在运行的总数。 */
const failures = computed(() => sites.items.filter(site => site.status === "failed"));
</script>

<template>
  <div class="page-heading">
    <div class="overview-heading">
      <h1>{{ t("home.overview") }}</h1>
      <AppMenu align="start">
        <template #trigger>
          <button class="text-action">
            <span class="truncate">{{ selected ? selected.name : t("home.all") }}</span>
            <ChevronDown />
          </button>
        </template>
        <DropdownMenuItem @select="router.replace({ name: 'home' })">
          {{ t("home.all") }} <Check v-if="!selected" class="ml-auto" />
        </DropdownMenuItem>
        <DropdownMenuItem
          v-for="site in sites.items" :key="site.id"
          @select="router.replace({ name: 'home', query: { site: site.id } })"
        >
          <span class="max-w-52 truncate">{{ site.name }}</span>
          <Check v-if="selected?.id === site.id" class="ml-auto" />
        </DropdownMenuItem>
      </AppMenu>
    </div>
    <AddSiteButton />
  </div>
  <OverviewStats :site-id="selected?.id" :total="selected ? 1 : sites.items.length"
    :running="selected ? Number(selected.status === 'running') : sites.running.length" />
  <LibraryEmpty v-if="!sites.items.length" />
  <template v-else>

    <div class="section-heading">
      <div class="quick-heading">
        <h2>{{ t("home.quick") }}</h2>
        <RadioGroupRoot v-model="mode" orientation="horizontal" class="segments compact-tabs filters" :aria-label="t('home.quick')">
          <SelectionPill :value="mode" />
          <RadioGroupItem v-for="(icon, key) in modes" :key="key" :value="key">
            <component :is="icon" />{{ t("home." + key) }}
          </RadioGroupItem>
        </RadioGroupRoot>
      </div>
      <RouterLink to="/sites" class="text-action">{{ t("home.seeAll") }} <ChevronRight /></RouterLink>
    </div>
    <div ref="area" class="site-area">
      <div v-if="quickSites.length" :key="mode" ref="entries" class="site-grid recent" :class="{ sorting: moving >= 0 }">
        <SiteEntry
          v-for="(site, index) in quickSites" :key="site.id" :site="site" view="recent"
          :data-order="showingFavorites ? index : undefined"
          :title="showingFavorites ? t('home.sortFavorites') : undefined"
          :class="{ moving: moving === index, target: target === index }"
          :style="moving === index ? { translate: offset } : undefined"
          @pointerdown="showingFavorites && begin($event, index)"
          @keydown.alt.left.prevent="showingFavorites && move(index, index - 1)"
          @keydown.alt.right.prevent="showingFavorites && move(index, index + 1)"
        />
      </div>
      <p v-else class="surface empty-quick">{{ t(showingFavorites ? "home.emptyFavorites" : "home.emptyRecent") }}</p>

      <section ref="tail">
        <div v-for="site in failures" :key="site.id" class="failure surface" role="alert">
          <CircleAlert />
          <button class="truncate" @click="panels.details(site.id, 'settings')">{{ site.name }}</button>
          <span>{{ explain(site.error) }}</span>
          <button class="text-action" @click="runtime.control(site.id, 'start')">{{ t("sites.retry") }}</button>
        </div>
        <div class="section-heading">
          <h2>{{ t("home.runningSites") }} <span class="section-count">{{ sites.running.length }}</span></h2>
        </div>
        <div class="surface site-list">
          <SiteEntry v-for="site in sites.running" :key="site.id" :site="site" view="running" :now="now.getTime()" />
          <p v-if="!sites.running.length" class="py-5 text-center text-muted-foreground">
            {{ t("home.noRunning") }}
          </p>
        </div>
      </section>
    </div>
  </template>
</template>

<style scoped>
.overview-heading { display: flex; align-items: center; gap: 12px; min-width: 0; }
.overview-heading h1 { white-space: nowrap; }
.overview-heading button { min-width: 0; max-width: 26vw; gap: .38rem; color: var(--muted-foreground); }
.section-heading { min-height: 28px; margin-bottom: 8px; }
.page > .section-heading { margin-top: var(--section-gap); }
section { padding-block: var(--section-gap) 16px; }
.section-heading a { gap: 4px; padding: 4px 0 4px 8px; font-size: .87rem; color: var(--muted-foreground); }
.section-heading a:hover { color: var(--highlight); }
.quick-heading, .failure { display: flex; align-items: center; gap: 12px; }
.quick-heading h2 { white-space: nowrap; }
.empty-quick { padding: 36px 16px; color: var(--muted-foreground); text-align: center; }
.failure { padding: 10px 16px; margin-bottom: 12px; font-size: .9rem; }
.failure svg { color: var(--destructive); }
.failure span { flex: 1; color: var(--muted-foreground); }
.failure button:first-of-type { max-width: 24%; font-weight: 600; }
.failure button:last-of-type { margin-left: auto; color: var(--highlight); }
.recent [data-order] { touch-action: none; }
.recent.sorting { cursor: grabbing; }
.recent .moving {
  position: relative;
  z-index: 1;
  pointer-events: none;
  box-shadow: var(--floating-shadow);
  scale: 1.03;
  opacity: .93;
}
.recent .target { outline: 2px solid var(--ring); outline-offset: 2px; }
/* 最近使用只展示名称，小窗口也能容纳三列。 */
@container (576px <= width < 736px) {
  .recent { --site-columns: 3; }
}
@media (max-width: 760px) {
  .quick-heading .compact-tabs svg { display: none; }
}
@media (max-width: 579px) {
  .quick-heading { flex-wrap: wrap; gap: 4px; }
  .quick-heading .compact-tabs svg { display: none; }
  .overview-heading { flex-wrap: wrap; gap: .1rem; }
  .overview-heading button { padding: 0; max-width: 42vw; }
}
@media (max-width: 389px) {
  .overview-heading h1 { font-size: 1.3rem; }
}
</style>
