<script setup lang="ts">
import { ChevronRight, Clock3, FolderPlus, Star } from "@lucide/vue";
import { RadioGroupItem, RadioGroupRoot } from "reka-ui";
import { computed, ref, useTemplateRef } from "vue";
import { useI18n } from "vue-i18n";
import { RouterLink } from "vue-router";
import SelectionPill from "@/components/common/SelectionPill.vue";
import SiteCard from "@/components/sites/shared/SiteCard.vue";
import { usePointerOrder } from "@/composables/usePointerOrder";
import { useSiteCapacity } from "@/features/sites/composables/useSiteCapacity";
import { useSitesStore } from "@/features/sites/store";

const { t } = useI18n();
const sites = useSitesStore();
const capacity = useSiteCapacity(
  useTemplateRef<HTMLElement>("area"),
  useTemplateRef<HTMLElement>("entries"),
  useTemplateRef<HTMLElement>("tail"),
);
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
</script>

<template>
  <div class="section-heading">
    <div class="quick-heading">
      <h2>{{ t("home.quick") }}</h2>
      <RadioGroupRoot v-model="mode" orientation="horizontal" class="segments compact-tabs" data-site-filter :aria-label="t('home.quick')">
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
      <SiteCard
        v-for="(site, index) in quickSites" :key="site.id" :site="site" quick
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

    <section ref="tail"><slot name="below" /></section>
  </div>
</template>

<style scoped>
.section-heading { min-height: 28px; margin: var(--section-gap) 0 8px; }
section { padding-block: var(--section-gap) 16px; }
.section-heading a { gap: 4px; padding: 4px 0 4px 8px; font-size: .87rem; color: var(--muted-foreground); }
.section-heading a:hover { color: var(--highlight); }
.quick-heading { display: flex; align-items: center; gap: 12px; }
.quick-heading h2 { white-space: nowrap; }
.empty-quick { padding: 36px 16px; color: var(--muted-foreground); text-align: center; }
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
}
</style>
