<script setup lang="ts">
/** @file 工作台的访问概览。数值和最近七天的小图使用同一份每日统计。 */
import { Activity, Copy, Eye, Users } from "@lucide/vue";
import { computed } from "vue";
import { useRouter } from "vue-router";
import OverviewStatCard from "@/components/home/overview/OverviewStatCard.vue";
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
    <OverviewStatCard v-for="stat in metrics" :key="stat.id" :stat="stat" @select="drillDown(stat.id)">
      <svg v-if="stat.id === 'visitors'" class="sparkline" viewBox="0 0 120 44" aria-hidden="true">
        <polyline :points="line" fill="none" stroke="currentColor" stroke-linejoin="round" stroke-width="1.7" />
      </svg>
      <span v-else-if="stat.id === 'views'" class="bars" aria-hidden="true">
        <i v-for="(day, index) in week" :key="index" :style="{ height: (100 * day.views / peakViews) + '%' }" />
      </span>
      <img v-else :src="stat.id === 'running' ? '/pulse.webp' : '/windows.webp'" alt="" />
    </OverviewStatCard>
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
.metric .bars i { flex: 1; min-height: 2px; background: var(--primary); opacity: .46; border-radius: calc(var(--small-radius) / 2); }
.metric .bars i:last-child { opacity: 1; }
.metric.total img { width: 27%; max-height: 51%; bottom: 13%; }
.metric.running img { width: 34%; bottom: 18%; right: 8%; }
@media (max-width: 639px) {
  .metrics { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
@media (max-width: 389px) {
  .metric.views .bars { width: 31%; right: 6%; }
}
</style>
