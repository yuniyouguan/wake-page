<script setup lang="ts">
/** @file 按名称或端口直接启动并打开，预览入口只显示快照。 */
import { ArrowUpRight, Eye, Search } from "@lucide/vue";
import { DialogDescription, DialogTitle } from "reka-ui";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { ScrollArea } from "@/components/ui/scroll-area";
import { useRuntimeStore } from "@/features/runtime/store";
import CategoryIcon from "@/features/categories/CategoryIcon.vue";
import { siteAddress } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 搜索框与结果列表共用当前语言。 */
const { t } = useI18n();
/** 全局搜索与网站库使用相同的匹配规则。 */
const sites = useSitesStore();
/** 弹窗处理预览和焦点恢复。 */
const panels = useSitePanelsStore();
/** 打开时启动或复用网站。 */
const runtime = useRuntimeStore();
/** 每次重新进入时从空查询开始。 */
const query = ref("");
/** 本地输入即时匹配。 */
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
    <div v-for="(site, index) in results" :key="site.id" class="search-row" :style="{ '--step': Math.min(index, 3) }">
      <button class="result-link" :disabled="runtime.busy(site)" @click="launch(site.id)">
        <CategoryIcon :item="sites.category(site.category)" />
        <span class="truncate">{{ site.name }}</span>
        <small>{{ siteAddress(site) }}</small>
        <ArrowUpRight />
      </button>
      <button :aria-label="t('sites.preview') + ' · ' + site.name" :title="t('sites.preview')" @click="panels.preview(site.id)">
        <Eye />
      </button>
    </div>
    <p v-if="!results.length">{{ t(sites.items.length ? "sites.empty" : "home.emptySites") }}</p>
  </ScrollArea>
</template>

<style>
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
.results button {
  display: flex;
  align-items: center;
  min-height: var(--result-row-height);
  gap: 8px;
  padding: .45rem;
  min-width: 0;
  border-radius: .55rem;
  font-size: .94rem;
}
.results button:hover, .results button:focus-visible { background: var(--muted); outline-offset: -2px; }
.results button > span:nth-child(2) { margin-right: auto; }
.results small, .results button > svg { color: var(--muted-foreground); }
.search-row { display: flex; align-items: center; gap: 4px; }
.search-row .result-link { flex: 1; }
</style>
