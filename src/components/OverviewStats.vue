<script setup lang="ts">
/** @file 工作台的访问概览。数值按站点筛选，缩略图形仅作为静态示意。 */
import { Activity, Copy, Eye, Info, Users } from "@lucide/vue";
import {
  TooltipArrow, TooltipContent, TooltipPortal, TooltipProvider, TooltipRoot, TooltipTrigger,
} from "reka-ui";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import type { Site } from "@/stores/sites";

/** 参与当前统计的网站。 */
const props = defineProps<{ sites: Site[] }>();
/** 指标名称。 */
const { t } = useI18n();
/** 汇总筛选后的示例数据。 */
const metrics = computed(() => [
  { id: "visitors", icon: Users, value: props.sites.reduce((sum, site) => sum + site.visitors, 0) },
  { id: "views", icon: Eye, art: "/views.webp", value: props.sites.reduce((sum, site) => sum + site.views, 0) },
  { id: "running", icon: Activity, art: "/pulse.webp", value: props.sites.filter(site => site.running).length },
  { id: "total", icon: Copy, art: "/windows.webp", value: props.sites.length },
]);
</script>

<template>
  <dl class="metrics">
    <div v-for="stat in metrics" :key="stat.id" class="surface metric" :class="stat.id">
      <dt>
        <component :is="stat.icon" />
        <TooltipProvider v-if="stat.id === 'visitors'" :delay-duration="240">
          <TooltipRoot>
            <TooltipTrigger as="span" tabindex="0" class="metric-help">
              {{ t("home.visitors") }} <Info aria-hidden="true" />
            </TooltipTrigger>
            <TooltipPortal>
              <TooltipContent class="metric-tip" side="top" :side-offset="3" :collision-padding="8">
                {{ t("home.visitHint") }}
                <TooltipArrow :width="8" :height="4" />
              </TooltipContent>
            </TooltipPortal>
          </TooltipRoot>
        </TooltipProvider>
        <template v-else>{{ t("home." + stat.id) }}</template>
      </dt>
      <dd>{{ stat.value }}</dd>
      <img v-if="stat.art" :src="stat.art" alt="" />
    </div>
  </dl>
</template>

<style scoped>
.metrics {
  margin-top: var(--card-gap);
  display: grid;
  gap: var(--card-gap);
  grid-template-columns: repeat(4, minmax(0, 1fr));
  font-variant-numeric: tabular-nums;
}
.metric {
  position: relative;
  height: 96px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  padding: 16px;
  overflow: hidden;
}
.metric dt { display: flex; align-items: center; gap: 8px; font-size: .93rem; font-weight: 500; }
.metric:not(.visitors) dt { color: var(--muted-foreground); }
.metric dt svg { width: 1.16rem; height: 1.16rem; }
.metric-help { display: inline-flex; align-items: center; gap: 4px; cursor: help; border-radius: 3px; }
.metric-help:focus-visible { outline: 1px solid currentColor; outline-offset: 2px; }
.metric dt .metric-help svg { width: 1em; height: 1em; opacity: .8; }
/* 说明浮在卡片外，箭头与缩放原点始终跟随指标名称。 */
:global(.metric-tip) {
  padding: 3px 8px;
  border-radius: 5px;
  font-size: .86rem;
  line-height: 1.2;
  background: var(--foreground);
  fill: var(--foreground);
  color: var(--background);
  box-shadow: var(--floating-shadow);
  transform-origin: var(--reka-tooltip-content-transform-origin);
  animation: tip-in var(--motion-control) var(--ease-out-soft);
}
:global(.metric-tip[data-state="closed"]) { animation: tip-out var(--motion-press) ease-in forwards; }
@keyframes tip-in { from { opacity: 0; transform: scale(.94); } }
@keyframes tip-out { to { opacity: 0; transform: scale(.97); } }
.metric dd { font-weight: 620; letter-spacing: -.035em; line-height: 1.08; font-size: 2.43rem; }
.metric.visitors {
  color: white;
  background: var(--primary) url("/visitors.webp") center / 100% 100% no-repeat;
}
.metric > img {
  position: absolute;
  right: 7%;
  bottom: 18%;
  width: 32%;
  max-height: 42%;
  object-fit: contain;
}
.metric.total img { width: 27%; max-height: 51%; bottom: 13%; }
.metric.running img { width: 34%; bottom: 18%; right: 8%; }
@media (max-height: 840px), (max-width: 900px) {
  .metric { height: 88px; padding-block: 12px; }
}
@media (max-width: 900px) {
  .metric { padding-inline: 12px; }
  .metric dd { font-size: 2.08rem; }
  .metric dt { font-size: .9rem; gap: .4rem; }
}
@media (max-width: 700px) {
  .metric dt { font-size: .85rem; gap: 4px; }
}
@media (max-width: 639px) {
  .metrics { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
@media (max-width: 389px) {
  .metric { padding: .8rem .6rem; }
  .metric dt { font-size: .85rem; line-height: 1.25; }
  .metric dd { font-size: 2.1rem; }
  .metric.views img { width: 31%; right: 6%; }
}
</style>
