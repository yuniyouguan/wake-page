<script setup lang="ts">
import { ChartNoAxesCombined, X } from "@lucide/vue";
import { DialogClose, DialogDescription, DialogTitle } from "reka-ui";
import { useI18n } from "vue-i18n";
import CategoryIcon from "@/components/sites/categories/CategoryIcon.vue";
import SiteFavoriteButton from "@/components/sites/shared/SiteFavoriteButton.vue";
import SiteStatus from "@/components/sites/shared/SiteStatus.vue";
import { Button } from "@/components/ui/button";
import { categoryName } from "@/features/categories/model";
import { siteTypeLabels } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";

defineProps<{ site?: Site }>();
const sites = useSitesStore();
const { t } = useI18n();
</script>

<template>
  <header class="drawer-heading">
    <CategoryIcon v-if="site" :item="sites.category(site.category)" />
    <span v-else class="trend-icon"><ChartNoAxesCombined /></span>
    <div class="min-w-0 flex-1">
      <DialogTitle class="truncate">{{ site ? site.name : t("detail.traffic") }}</DialogTitle>
      <DialogDescription v-if="site" class="drawer-subtitle">
        <SiteStatus :status="site.live.status" />
        <span>{{ siteTypeLabels[site.service.driver] }}</span>
        <span class="truncate">{{ categoryName(sites.category(site.category)) }}</span>
      </DialogDescription>
      <DialogDescription v-else class="drawer-subtitle">{{ t("home.all") }}</DialogDescription>
    </div>
    <SiteFavoriteButton v-if="site" :site="site" size="icon-lg" />
    <DialogClose as-child>
      <Button variant="ghost" size="icon-lg" :aria-label="t('app.close')"><X /></Button>
    </DialogClose>
  </header>
</template>

<style scoped>
.drawer-heading, .drawer-subtitle { display: flex; align-items: center; gap: 8px; }
.drawer-heading { padding: 20px var(--drawer-gap) 16px; }
.drawer-heading .site-icon, .trend-icon {
  display: grid;
  place-items: center;
  width: 40px;
  height: 40px;
  border-radius: calc(var(--radius) + 2px);
  margin-right: 4px;
}
.trend-icon { background: var(--selection); color: var(--highlight); }
.drawer-heading :is(.site-icon, .trend-icon) :deep(svg) { width: 23px; height: 23px; }
.drawer-heading h2 { font-size: 1.22rem; }
.drawer-subtitle { color: var(--muted-foreground); font-size: .85rem; margin-top: 2px; }
.drawer-subtitle > span + span { line-height: 1; border-left: 1px solid var(--border); padding-left: 8px; }
@media (max-height: 560px), (max-width: 420px) {
  .drawer-heading { padding-block: 12px; }
}
</style>
