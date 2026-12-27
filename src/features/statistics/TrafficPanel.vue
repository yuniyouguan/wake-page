<script setup lang="ts">
/** @file 工作台和网站详情共用的访问趋势。全站与单站都按本地自然日聚合。 */
import { RadioGroupItem, RadioGroupRoot } from "reka-ui";
import { computed, ref, useId, watch } from "vue";
import { useI18n } from "vue-i18n";
import SelectionPill from "@/components/common/SelectionPill.vue";
import { useTrafficStore } from "@/features/statistics/store";
import { type TrafficSite, type Metric, trafficMetrics, trafficTotals } from "@/features/statistics/metrics";

/** 全站统计显示今日排行，单站点显示每日明细。 */
const props = defineProps<{
  /** 参与汇总的网站。 */
  sites: TrafficSite[];
  /** 由触发统计卡指定的初始指标。 */
  initial: Metric;
  /** 是否展示全部网站的排行。 */
  aggregate?: boolean;
}>();
/** 日期和统计名称使用当前语言。 */
const { t, locale } = useI18n();
/** 只消费按日汇总，排行无需初始化网站详情。 */
const traffic = useTrafficStore();
/** 选中的趋势。 */
const metric = ref<Metric>(props.initial);
/** 默认显示最近一周。 */
const days = ref(7);
/** 在图表内指向的日期，默认今天。 */
const cursor = ref(days.value - 1);
/** 折线下方的独立渐变，避免多实例引用其他图表。 */
const fillId = useId();

/** 按站点计算再求和，全站与单站口径保持一致。 */
const series = computed(() => {
  const format = new Intl.DateTimeFormat(locale.value, { month: "numeric", day: "numeric" });
  const date = new Date();
  return Array.from({ length: days.value }, (_, daysAgo) => {
    const label = format.format(date);
    date.setDate(date.getDate() - 1);
    return { label, ...trafficTotals(traffic.rows, daysAgo, props.aggregate ? undefined : props.sites[0]?.id) };
  });
});
/** 当前指标按图表方向从早到晚排列，折线和日均值使用同一份数据。 */
const dailyValues = computed(() => series.value.map(day => day[metric.value]).reverse());
/** 当前周期的日均值在切换时间范围时同步更新。 */
const average = computed(() => {
  const total = dailyValues.value.reduce((sum, value) => sum + value, 0);
  return (total / days.value).toLocaleString(locale.value, { maximumFractionDigits: 1 });
});
/** 日期从左至右排列，纵坐标顶部保留指示点的半径。 */
const points = computed(() => {
  const peak = Math.max(1, ...dailyValues.value);
  return dailyValues.value.map((value, index) => ({
    x: index * 360 / (days.value - 1), y: 124 - 112 * value / peak,
  }));
});
/** 折线与填充共享同一路径。 */
const line = computed(() => points.value.map(point => point.x + "," + point.y).join(" "));
/** 最近的日期排在明细表最前。 */
const selected = computed(() => series.value[days.value - 1 - cursor.value]);
/** 全站排行只对副本排序，不打乱快速启动。 */
const ranked = computed(() => props.sites.map(site => ({
  id: site.id, name: site.name, visitors: traffic.today.get(site.id)?.visitors ?? 0,
  views: traffic.today.get(site.id)?.views ?? 0,
})).sort((a, b) => b[metric.value] - a[metric.value]));

/** 将水平指针位置吸附到最近的一天。 */
function inspect(event: PointerEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
  const fraction = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
  cursor.value = Math.round(fraction * (days.value - 1));
}

watch(days, count => { cursor.value = count - 1; });
</script>

<template>
  <div class="traffic-heading">
    <h3>{{ t("traffic.dayTotal", { metric: t("traffic." + metric) }) }} <strong>{{ average }}</strong></h3>
    <RadioGroupRoot v-model="days" class="segments compact-tabs" orientation="horizontal" :aria-label="t('traffic.range')">
      <SelectionPill :value="String(days)" />
      <RadioGroupItem v-for="count in [7, 30]" :key="count" :value="count">
        {{ t("traffic.days", { count }) }}
      </RadioGroupItem>
    </RadioGroupRoot>
  </div>
  <RadioGroupRoot v-model="metric" class="summaries" orientation="horizontal" :aria-label="t('detail.traffic')">
    <RadioGroupItem v-for="key in trafficMetrics" :key="key" :value="key">
      <span>{{ t("home." + key) }}</span>
      <strong>{{ series[0][key] }}</strong>
    </RadioGroupItem>
  </RadioGroupRoot>
  <template v-if="dailyValues.some(Boolean)">
    <p class="readout">{{ selected.label }} · {{ t("traffic." + metric) }} <b>{{ selected[metric] }}</b></p>
    <div
      class="chart" role="slider" tabindex="0" :aria-label="t('traffic.' + metric)"
      :aria-valuemin="1" :aria-valuemax="days" :aria-valuenow="cursor + 1"
      :aria-valuetext="selected.label + ' · ' + selected[metric]"
      @pointermove="inspect" @pointerleave="cursor = days - 1"
      @keydown.left.prevent="cursor = Math.max(0, cursor - 1)"
      @keydown.right.prevent="cursor = Math.min(days - 1, cursor + 1)"
      @keydown.home.prevent="cursor = 0" @keydown.end.prevent="cursor = days - 1"
    >
      <svg viewBox="0 0 360 132" aria-hidden="true">
        <defs>
          <linearGradient :id="fillId" x1="0" x2="0" y1="0" y2="1">
            <stop stop-color="currentColor" stop-opacity=".21" />
            <stop offset="1" stop-color="currentColor" stop-opacity=".01" />
          </linearGradient>
        </defs>
        <path v-for="y in [12, 40, 68, 96, 124]" :key="y" :d="'M0 ' + y + 'h360'" stroke="var(--border)" stroke-dasharray="3 4" />
        <polygon :points="'0,124 ' + line + ' 360,124'" :fill="'url(#' + fillId + ')'" />
        <polyline :points="line" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linejoin="round" />
        <line :x1="points[cursor].x" :x2="points[cursor].x" y1="4" y2="124" stroke="currentColor" opacity=".4" />
        <circle :cx="points[cursor].x" :cy="points[cursor].y" r="4" fill="currentColor" stroke="var(--card)" stroke-width="2" />
      </svg>
    </div>
    <div class="timeline subtle">
      <span v-for="index in days === 7 ? [6, 4, 2, 0] : [29, 22, 15, 7, 0]" :key="index">
        {{ index ? series[index].label : t("traffic.today") }}
      </span>
    </div>
  </template>
  <p v-else class="subtle empty-chart">{{ t("traffic.empty") }}</p>

  <h3>{{ t(aggregate ? "traffic.bySite" : "traffic.byDay") }}</h3>
  <table>
    <thead>
      <tr>
        <th>{{ t(aggregate ? "sites.name" : "traffic.date") }}</th>
        <th v-for="key in trafficMetrics" :key="key">{{ t("traffic." + key) }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="item in aggregate ? ranked : series" :key="'id' in item ? item.id : item.label">
        <td>
          <div v-if="'id' in item" class="rank-name">
            <span class="truncate">{{ item.name }}</span>
          </div>
          <template v-else>{{ item.label }}</template>
        </td>
        <td v-for="key in trafficMetrics" :key="key">{{ item[key] }}</td>
      </tr>
    </tbody>
  </table>
  <p class="subtle mt-3">{{ t("traffic.method") }}</p>
</template>

<style scoped>
.traffic-heading, .timeline, .rank-name { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.traffic-heading { flex-wrap: wrap; }
.traffic-heading h3 { font-size: .91rem; font-weight: 500; color: var(--muted-foreground); }
.traffic-heading h3 strong { margin-left: 4px; color: var(--foreground); font-size: 1.14rem; }
.summaries { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin: 14px 0; }
.summaries button {
  display: grid;
  gap: 2px;
  padding: 10px 12px;
  background: var(--background);
  border: 1px solid transparent;
  border-radius: .7rem;
  text-align: left;
  font-size: .87rem;
  color: var(--muted-foreground);
  transition: background-color var(--motion-color), border-color var(--motion-color);
}
.summaries button:hover { border-color: var(--border); }
.summaries strong { font-size: 1.6rem; color: var(--foreground); font-weight: 610; }
.summaries button[data-state="checked"] { background: var(--selection); border-color: var(--ring); }
.summaries button[data-state="checked"], .summaries button[data-state="checked"] strong { color: var(--highlight); }
.readout { font-size: .86rem; color: var(--muted-foreground); }
.readout b { color: var(--foreground); padding-left: 4px; }
.chart { margin: 4px 5px 0; color: var(--highlight); cursor: crosshair; }
.chart svg { display: block; width: 100%; overflow: visible; }
.chart:focus-visible { outline: 2px solid var(--ring); outline-offset: 3px; }
.timeline { margin-bottom: 22px; }
.empty-chart { padding: 44px 0; text-align: center; }
table { width: 100%; margin-top: 6px; table-layout: fixed; font-size: .89rem; font-variant-numeric: tabular-nums; }
th, td { text-align: right; border-bottom: 1px solid var(--border); height: 36px; }
th { font-weight: 500; color: var(--muted-foreground); font-size: .86rem; }
th:first-child, td:first-child { text-align: left; width: 51%; }
.rank-name { justify-content: flex-start; }
</style>
