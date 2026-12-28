<script setup lang="ts">
/** @file 网格和列表共用按可见区域计算的分页，切换布局时保留正在浏览的站点。 */
import { ChevronLeft, ChevronRight } from "@lucide/vue";
import { useNow } from "@vueuse/core";
import {
  PaginationEllipsis, PaginationList, PaginationListItem, PaginationNext, PaginationPrev, PaginationRoot,
} from "reka-ui";
import { computed, useTemplateRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import SiteCard from "@/components/sites/shared/SiteCard.vue";
import SiteRow from "@/components/sites/shared/SiteRow.vue";
import { useSiteCapacity } from "@/features/sites/composables/useSiteCapacity";
import type { SiteView } from "@/features/sites/composables/useSiteFilters";
import type { Site } from "@/features/sites/types";

const props = defineProps<{ results: Site[]; view: SiteView }>();
const anchor = defineModel<number>("anchor", { required: true });
const emit = defineEmits<{ pageChange: [] }>();
const { t } = useI18n();
const now = useNow({ interval: 60000 });
const pageSize = useSiteCapacity(
  useTemplateRef<HTMLElement>("area"),
  useTemplateRef<HTMLElement>("entries"),
  useTemplateRef<HTMLElement>("tail"),
);
/** 页码随可用容量变化，只有主动翻页时才重设浏览位置。 */
const page = computed({
  get: () => Math.floor(anchor.value / pageSize.value) + 1,
  set: (value: number) => { anchor.value = (value - 1) * pageSize.value; },
});
/** 当前页的网站。 */
const visibleSites = computed(() => {
  const start = (page.value - 1) * pageSize.value;
  return props.results.slice(start, start + pageSize.value);
});

watch(() => props.results.length, count => {
  if (anchor.value >= count) anchor.value = Math.max(0, count - 1);
});
watch(page, () => emit("pageChange"), { flush: "post" });
</script>

<template>
  <div ref="area" class="site-area">
    <div :key="view" ref="entries" :class="view === 'grid' ? 'site-grid' : 'surface site-list'">
      <div v-if="view === 'list'" class="library-row list-heading" data-site-heading>
        <span>{{ t("sites.name") }}</span>
        <span class="entry-type">{{ t("sites.type") }}</span>
        <span>{{ t("sites.status") }}</span>
        <span class="entry-address">{{ t("sites.port") }}</span>
        <span class="last-used">{{ t("sites.lastUsed") }}</span>
        <span>{{ t("sites.actions") }}</span>
      </div>
      <template v-if="view === 'grid'">
        <SiteCard v-for="site in visibleSites" :key="site.id" :site="site" />
      </template>
      <template v-else>
        <SiteRow v-for="site in visibleSites" :key="site.id" :site="site" :now="now.getTime()" />
      </template>
    </div>
    <footer ref="tail">
      <span aria-live="polite">{{ t("sites.total", { count: results.length }) }}</span>
      <PaginationRoot
        v-if="results.length > pageSize" v-model:page="page" :total="results.length"
        :items-per-page="pageSize" :sibling-count="1" show-edges :aria-label="t('sites.pages')"
      >
        <PaginationList v-slot="{ items }" class="pages">
          <PaginationPrev :aria-label="t('sites.prev')"><ChevronLeft /></PaginationPrev>
          <template v-for="(item, index) in items" :key="item.type === 'page' ? item.value : 'gap-' + index">
            <PaginationListItem
              v-if="item.type === 'page'" :value="item.value" :aria-label="t('sites.page', { page: item.value })"
            />
            <PaginationEllipsis v-else>…</PaginationEllipsis>
          </template>
          <PaginationNext :aria-label="t('sites.next')"><ChevronRight /></PaginationNext>
        </PaginationList>
      </PaginationRoot>
    </footer>
  </div>
</template>

<style scoped>
.list-heading {
  min-height: 38px;
  border-bottom: 1px solid var(--border);
  font-size: .85rem;
  color: var(--muted-foreground);
  font-weight: 500;
}
.list-heading span:last-child { text-align: right; padding-right: 4px; }
/* 统计行和翻页控件等高，避免刚好放得下一页时因控件显隐反复分页。 */
footer, .pages { display: flex; align-items: center; }
footer {
  justify-content: space-between;
  gap: 8px;
  padding-block: var(--card-gap) 16px;
  font-size: .88rem;
}
footer span { line-height: 28px; color: var(--muted-foreground); }
.pages { gap: 4px; }
.pages button {
  display: grid;
  place-items: center;
  min-width: 28px;
  height: 28px;
  padding-inline: 4px;
  border-radius: var(--compact-radius);
  border: 1px solid var(--border);
  background: color-mix(in srgb, var(--card) 60%, transparent);
}
.pages button:enabled:hover { background: var(--card); color: var(--highlight); }
.pages button[aria-current="page"],
.pages button[aria-current="page"]:enabled:hover {
  background: var(--primary);
  color: white;
  border-color: transparent;
}
.pages button:disabled { opacity: .52; }
</style>
