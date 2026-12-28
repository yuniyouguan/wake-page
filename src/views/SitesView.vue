<script setup lang="ts">
import { List, Search, X } from "@lucide/vue";
import { ref, useTemplateRef } from "vue";
import { useI18n } from "vue-i18n";
import { useRoute } from "vue-router";
import SiteResults from "@/components/sites/library/SiteResults.vue";
import SiteToolbar from "@/components/sites/library/SiteToolbar.vue";
import AddSiteButton from "@/components/sites/shared/AddSiteButton.vue";
import LibraryEmpty from "@/components/sites/shared/LibraryEmpty.vue";
import { useSiteFilters, type SiteView } from "@/features/sites/composables/useSiteFilters";
import { useSitesStore } from "@/features/sites/store";

const { t } = useI18n();
const sites = useSitesStore();
const { search, filter, category, counts, order, results, anchor, resetFilters } = useSiteFilters(useRoute().query);
const view = ref<SiteView>("grid");
const heading = useTemplateRef<HTMLElement>("heading");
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
  <SiteToolbar
    v-model:filter="filter" v-model:category="category" v-model:order="order" v-model:view="view"
    :counts="counts"
  />
  <SiteResults
    v-if="results.length" v-model:anchor="anchor" :results="results" :view="view"
    @page-change="heading?.scrollIntoView({ block: 'start' })"
  />
  <LibraryEmpty v-else-if="!sites.items.length" />
  <div v-else class="empty">
    <List aria-hidden="true" />
    <p>{{ t("sites.empty") }}</p>
    <button class="text-action" @click="resetFilters">{{ t("sites.clear") }}</button>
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
  border-radius: var(--radius);
  background: color-mix(in srgb, var(--card) 76%, transparent);
  border: 1px solid var(--border);
  color: var(--muted-foreground);
  transition: box-shadow var(--motion-color), background-color var(--motion-color);
}
.library-search:focus-within { box-shadow: 0 0 0 2px var(--ring); background: var(--card); }
.library-search input { flex: 1; min-width: 0; color: var(--foreground); outline: none; font-size: .89rem; }
.library-search input::placeholder { color: var(--muted-foreground); }
.library-search button { padding: 3px; border-radius: var(--small-radius); }
.library-search button:hover { background: var(--hover); }
.empty { color: var(--muted-foreground); display: grid; justify-items: center; gap: .75rem; padding-block: 12vh; }
.empty svg { width: 2rem; height: 2rem; }
.empty button { color: var(--highlight); }
@media (max-width: 510px) {
  .page-heading { flex-wrap: wrap; }
  .library-search { order: 3; width: 100%; }
}
</style>
