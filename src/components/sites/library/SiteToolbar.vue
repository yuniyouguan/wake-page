<script setup lang="ts">
import { LayoutGrid, List } from "@lucide/vue";
import { RadioGroupItem, RadioGroupRoot, Separator } from "reka-ui";
import { useI18n } from "vue-i18n";
import SelectionPill from "@/components/common/SelectionPill.vue";
import CategorySelect from "@/components/sites/categories/CategorySelect.vue";
import SiteSortMenu from "@/components/sites/library/SiteSortMenu.vue";
import type { SiteFilter, SiteOrder, SiteView } from "@/features/sites/composables/useSiteFilters";
import { useSitesStore } from "@/features/sites/store";
import { useSitePanelsStore } from "@/stores/sitePanels";

defineProps<{ counts: Record<SiteFilter, number> }>();
const filter = defineModel<SiteFilter>("filter", { required: true });
const category = defineModel<string>("category", { required: true });
const order = defineModel<SiteOrder>("order", { required: true });
const view = defineModel<SiteView>("view", { required: true });
const { t } = useI18n();
const sites = useSitesStore();
const panels = useSitePanelsStore();
const views = { grid: LayoutGrid, list: List };
</script>

<template>
  <div class="toolbar">
    <RadioGroupRoot
      v-model="filter" class="segments filters" data-site-filter orientation="horizontal" :aria-label="t('sites.filter')"
    >
      <SelectionPill :value="filter" />
      <RadioGroupItem v-for="(count, status) in counts" :key="status" :value="status">
        {{ t("sites." + status) }} <span>{{ count }}</span>
      </RadioGroupItem>
    </RadioGroupRoot>

    <div class="tools">
      <CategorySelect
        v-model="category" :items="sites.choices" filter @manage="panels.showDialog('categories')"
      />
      <SiteSortMenu v-model="order" />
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
</template>

<style scoped>
.toolbar, .filters, .tools, .views { display: flex; align-items: center; }
.toolbar { justify-content: space-between; flex-wrap: wrap; gap: .65rem; margin-block: 12px var(--card-gap); }
.filters { --pill-color: var(--selection); gap: 4px; font-size: .93rem; }
.filters button {
  display: flex;
  gap: 8px;
  padding: 0 12px;
  min-height: 32px;
  align-items: center;
  font-weight: 500;
  white-space: nowrap;
}
.filters button[data-state="unchecked"]:hover { background: var(--hover); }
.filters button[data-state="checked"] { color: var(--highlight); }
.tools { gap: 12px; margin-left: auto; }
.divider { width: 1px; height: 1.18rem; background: currentColor; opacity: .22; }
.views { gap: 4px; border-radius: var(--compact-radius); corner-shape: var(--smooth-corner); }
.views button {
  display: grid;
  place-items: center;
  border: 1px solid var(--border);
  background: color-mix(in srgb, var(--card) 60%, transparent);
  width: 32px;
  height: 32px;
}
.views svg { width: 1.14rem; height: 1.14rem; }
.views button[data-state="unchecked"]:hover { background: var(--card); color: var(--highlight); }
.views button[data-state="checked"] { color: white; background: transparent; border-color: transparent; }
@media (max-width: 900px) {
  .filters button { padding-inline: 8px; }
  .tools { gap: 8px; }
}
@media (max-width: 760px) {
  .filters button { font-size: .89rem; gap: 4px; }
  .tools { gap: 4px; }
  .tools :deep(.text-action) { font-size: .88rem; }
}
</style>
