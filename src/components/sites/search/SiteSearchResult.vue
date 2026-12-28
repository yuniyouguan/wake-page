<script setup lang="ts">
import { ArrowUpRight, Eye } from "@lucide/vue";
import { useI18n } from "vue-i18n";
import CategoryIcon from "@/components/sites/categories/CategoryIcon.vue";
import { siteAddress } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";

defineProps<{ site: Site; busy: boolean }>();
defineEmits<{ open: []; preview: [] }>();
const sites = useSitesStore();
const { t } = useI18n();
</script>

<template>
  <div class="search-row">
    <button class="result-link" :disabled="busy" @click="$emit('open')">
      <CategoryIcon :item="sites.category(site.category)" />
      <span class="truncate">{{ site.name }}</span>
      <small>{{ siteAddress(site) }}</small>
      <ArrowUpRight />
    </button>
    <button :aria-label="t('sites.preview') + ' · ' + site.name" :title="t('sites.preview')" @click="$emit('preview')">
      <Eye />
    </button>
  </div>
</template>

<style scoped>
button {
  display: flex;
  align-items: center;
  min-height: var(--result-row-height);
  gap: 8px;
  padding: .45rem;
  min-width: 0;
  border-radius: var(--radius);
  font-size: .94rem;
}
button:hover, button:focus-visible { background: var(--muted); outline-offset: -2px; }
button > span:nth-child(2) { margin-right: auto; }
small, button > svg { color: var(--muted-foreground); }
.search-row { display: flex; align-items: center; gap: 4px; }
.search-row .result-link { flex: 1; }
</style>
