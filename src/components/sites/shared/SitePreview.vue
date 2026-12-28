<script setup lang="ts">
/** @file 快照预览不触发服务启动，也不会产生访客记录。 */
import { PanelsTopLeft } from "@lucide/vue";
import { DialogDescription, DialogTitle } from "reka-ui";
import { useI18n } from "vue-i18n";
import SiteCover from "@/components/sites/shared/SiteCover.vue";
import CategoryIcon from "@/components/sites/categories/CategoryIcon.vue";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";
import { explain } from "@/lib/issues";

/** 预览所选网站，更新后使用最新封面。 */
defineProps<{ site: Site }>();
/** 分类与卡片共用网站库。 */
const sites = useSitesStore();
/** 截图时间按当前语言显示。 */
const { t, locale } = useI18n();
</script>

<template>
  <DialogTitle class="flex items-center gap-2">
    <CategoryIcon :item="sites.category(site.category)" />
    <span class="truncate">{{ site.name }}</span>
  </DialogTitle>
  <DialogDescription v-if="site.live.error" role="alert">{{ explain(site.live.error) }}</DialogDescription>
  <DialogDescription v-else>
    {{ site.cover ? t("detail.captured", { time: new Date(site.cover).toLocaleString(locale) }) : site.entry }}
  </DialogDescription>
  <SiteCover :site="site">
    <div class="no-image">
      <PanelsTopLeft />
      <span>{{ t("dialogs.noPreview") }}</span>
      <small>{{ site.folder }}</small>
    </div>
  </SiteCover>
</template>

<style>
/* 快照接近 8:5，按窗口高度收窄整个面板，让矮窗口里的图片也与标题对齐。 */
.modal-panel.snapshot-panel { width: min(46rem, 92vw, 100dvh + 2.8rem); }
.snapshot-panel img { width: 100%; aspect-ratio: 8 / 5; height: auto; border-radius: var(--radius); margin-top: 1rem; }
.no-image {
  margin-top: 1rem;
  display: grid;
  justify-items: center;
  gap: .5rem;
  padding: 2rem;
  background: var(--background);
  border-radius: var(--radius);
  overflow-wrap: anywhere;
}
</style>
