<script setup lang="ts">
/** @file 按名称或端口直接启动并打开，预览入口只显示快照。 */
import { Search } from "@lucide/vue";
import { DialogDescription, DialogTitle } from "reka-ui";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import SiteSearchResult from "@/components/sites/search/SiteSearchResult.vue";
import { ScrollArea } from "@/components/ui/scroll-area";
import { useRuntimeStore } from "@/features/runtime/store";
import { useSitesStore } from "@/features/sites/store";
import { useSitePanelsStore } from "@/stores/sitePanels";

const { t } = useI18n();
const sites = useSitesStore();
const panels = useSitePanelsStore();
const runtime = useRuntimeStore();
const query = ref("");
const results = computed(() => sites.search(query.value));

/** 打开请求只提交一次，后续结果在桌面中展示。 */
function launch(id: string) {
  const site = sites.byId.get(id);
  if (!site || runtime.busy(site)) return;
  panels.dialog = null;
  void runtime.control(site.id, "open");
}
</script>

<template>
  <DialogTitle>{{ t("app.search") }}</DialogTitle>
  <DialogDescription class="sr-only">{{ t("dialogs.search") }}</DialogDescription>
  <label class="search-field">
    <Search />
    <input
      v-model="query" type="search" :placeholder="t('dialogs.search')" :aria-label="t('app.search')"
      @keydown.enter.prevent="!$event.isComposing && results[0] && launch(results[0].id)"
    />
  </label>
  <ScrollArea class="results" type="auto">
    <SiteSearchResult
      v-for="(site, index) in results" :key="site.id" :site="site" :busy="runtime.busy(site)"
      :style="{ '--step': Math.min(index, 3) }" @open="launch(site.id)" @preview="panels.preview(site.id)"
    />
    <p v-if="!results.length">{{ t(sites.items.length ? "sites.empty" : "home.emptySites") }}</p>
  </ScrollArea>
</template>

<style>
.modal-panel .search-field { position: relative; margin: 1rem 0 .45rem; }
.search-field svg { position: absolute; left: .78rem; top: .76rem; }
.modal-panel .search-field input { padding-left: 2.3rem; }
/* 滚动条放在弹窗右侧留白中，筛选前后各条结果的右边缘保持不变。 */
.results {
  --result-row-height: 38px;
  max-height: round(down, 45dvh, var(--result-row-height));
  margin-right: -10px;
}
.results > [data-slot="scroll-area-viewport"] { padding-right: 10px; }
/* 打开时前几条结果依次跟进，键入后立即展示匹配项。 */
.modal-panel[data-state="open"] .search-field:has(input:placeholder-shown) + .results .search-row {
  animation: result-in var(--motion-control) var(--ease-out-soft) calc(var(--step) * var(--motion-step)) backwards;
}
@keyframes result-in { from { opacity: .35; translate: 0 5px; } }
</style>
