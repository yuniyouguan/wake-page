<script setup lang="ts">
import { useI18n } from "vue-i18n";
import CategoryIcon from "@/components/sites/categories/CategoryIcon.vue";
import { useRuntimeStore } from "@/features/runtime/store";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";
import { useSitePanelsStore } from "@/stores/sitePanels";

defineProps<{ site: Site; quick?: boolean }>();
const { t } = useI18n();
const sites = useSitesStore();
const runtime = useRuntimeStore();
const panels = useSitePanelsStore();
</script>

<template>
  <div class="identity">
    <CategoryIcon :item="sites.category(site.category)" />
    <button
      class="entry-name truncate" :disabled="quick && runtime.busy(site)"
      :title="quick ? site.name : t('sites.details') + ' · ' + site.name"
      @click="quick ? runtime.control(site.id, 'open') : panels.details(site.id)"
    >
      {{ site.name }}
    </button>
  </div>
</template>

<style scoped>
.identity { display: flex; align-items: center; min-width: 0; gap: 8px; }
.entry-name { text-align: left; font-weight: 580; letter-spacing: -.01em; }
.entry-name:hover { color: var(--highlight); }
</style>
