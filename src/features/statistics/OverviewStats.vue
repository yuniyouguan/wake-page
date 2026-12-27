<script setup lang="ts">
/** @file 工作台的访问概览。数值和最近七天的小图使用同一份每日统计。 */
import { Activity, Copy, Eye, Info, Users } from "@lucide/vue";
import {
  TooltipArrow, TooltipContent, TooltipPortal, TooltipProvider, TooltipRoot, TooltipTrigger,
} from "reka-ui";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { useRouter } from "vue-router";
import { useTrafficStore } from "@/features/statistics/store";
import { type Metric, trafficTotals } from "@/features/statistics/metrics";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 选中网站时只汇总它的流量和运行状态。 */
const props = defineProps<{
  /** 可选的单站范围。 */
  siteId?: string;
  /** 当前范围已登记的网站数量。 */
  total: number;
  /** 实际就绪的服务数量。 */
  running: number;
}>();
/** 今日概览与趋势图共享统计快照。 */
const traffic = useTrafficStore();
/** 流量卡片打开当前范围的统计抽屉。 */
const panels = useSitePanelsStore();
/** 从数量卡片进入与数字一致的网站列表。 */
const router = useRouter();
/** 指标名称。 */
const { t } = useI18n();
/** 最近七天从左到右排列，缺失的日期显示为零。 */
const week = computed(() => Array.from({ length: 7 }, (_, index) =>
  trafficTotals(traffic.rows, 6 - index, props.siteId),
));
/** 空数据保留基线，避免误导用户已经有访问。 */
const line = computed(() => {
  const peak = Math.max(1, ...week.value.map(day => day.visitors));
  return week.value.map((day, index) => (index * 20) + "," + (38 - day.visitors * 34 / peak)).join(" ");
});
/** 当天柱高和前六天使用相同量程。 */
const peakViews = computed(() => Math.max(1, ...week.value.map(day => day.views)));
/** 两个流量指标和两个网站数量各自使用明确范围。 */
const metrics = computed(() => [
  { id: "visitors", icon: Users, value: week.value[6].visitors },
  { id: "views", icon: Eye, value: week.value[6].views },
  { id: "running", icon: Activity, value: props.running },
  { id: "total", icon: Copy, value: props.total },
] as const);

/** 统计卡保留当前选中的网站范围，避免点击后跳回全部网站。 */
function drillDown(id: Metric | "running" | "total") {
  if (id === "visitors" || id === "views") {
    panels.details(props.siteId, "traffic", id);
  } else {
    router.push({ name: "sites", query: { status: id === "running" ? id : undefined, site: props.siteId } });
  }
}
</script>

<template>
  <dl class="metrics">
    <div v-for="stat in metrics" :key="stat.id" class="surface metric" :class="stat.id">
      <dt>
        <component :is="stat.icon" />
        {{ t("home." + stat.id) }}
        <TooltipProvider v-if="stat.id === 'visitors'" :delay-duration="240">
          <TooltipRoot>
            <TooltipTrigger as="span" tabindex="0" class="metric-help" :aria-label="t('home.visitHint')">
              <Info aria-hidden="true" />
            </TooltipTrigger>
            <TooltipPortal>
              <TooltipContent class="metric-tip" side="top" :side-offset="3" :collision-padding="8">
                {{ t("home.visitHint") }}
                <TooltipArrow :width="8" :height="4" />
              </TooltipContent>
            </TooltipPortal>
          </TooltipRoot>
        </TooltipProvider>
      </dt>
      <dd>
        <button :aria-label="t('home.' + stat.id) + ' ' + stat.value" @click="drillDown(stat.id)">
          {{ stat.value }}
        </button>
      </dd>
      <svg v-if="stat.id === 'visitors'" class="sparkline" viewBox="0 0 120 44" aria-hidden="true">
        <polyline :points="line" fill="none" stroke="currentColor" stroke-linejoin="round" stroke-width="1.7" />
      </svg>
      <span v-else-if="stat.id === 'views'" class="bars" aria-hidden="true">
        <i v-for="(day, index) in week" :key="index" :style="{ height: (100 * day.views / peakViews) + '%' }" />
      </span>
      <img v-else :src="stat.id === 'running' ? '/pulse.webp' : '/windows.webp'" alt="" />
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
  transition: translate var(--motion-control) var(--ease-out-soft), box-shadow var(--motion-color);
}
.metric:has(button:hover) { translate: 0 -2px; box-shadow: var(--card-shadow), 0 6px 14px var(--hover); }
.metric:has(button:active) { translate: 0 0; transition-duration: var(--motion-press); }
.metric:has(button:focus-visible) { outline: 2px solid var(--ring); outline-offset: 2px; }
.metric button { letter-spacing: inherit; outline: none; }
.metric button::after { content: ""; position: absolute; inset: 0; }
.metric dt { display: flex; align-items: center; gap: 8px; font-size: .93rem; font-weight: 500; }
.metric:not(.visitors) dt { color: var(--muted-foreground); }
.metric dt svg { width: 1.16rem; height: 1.16rem; }
.metric-help { position: relative; z-index: 1; display: inline-flex; margin-left: -4px; cursor: help; border-radius: 3px; }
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
  background: linear-gradient(112deg, #233fdf, #2a78ff);
}
.metric > :is(img, .sparkline, .bars) {
  position: absolute;
  pointer-events: none;
  right: 7%;
  bottom: 18%;
  width: 32%;
  max-height: 42%;
  object-fit: contain;
}
.metric .sparkline { width: 45%; color: #57f5ff; filter: drop-shadow(0 2px 5px #42ddff94); }
.metric .bars { display: flex; align-items: end; gap: 4%; height: 40%; }
.metric .bars i { flex: 1; min-height: 2px; background: var(--primary); opacity: .46; border-radius: 3px; }
.metric .bars i:last-child { opacity: 1; }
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
  .metric.views .bars { width: 31%; right: 6%; }
}
</style>
