<script setup lang="ts">
/** @file 工作台和网站详情共用的访问趋势。全站与单站都按本地自然日聚合。 */
import { RadioGroupItem, RadioGroupRoot } from "reka-ui";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import SelectionPill from "@/components/common/SelectionPill.vue";
import TrafficChart from "@/components/statistics/TrafficChart.vue";
import TrafficTable from "@/components/statistics/TrafficTable.vue";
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
const { t, locale } = useI18n();
const traffic = useTrafficStore();
const metric = ref<Metric>(props.initial);
/** 默认显示最近一周。 */
const days = ref(7);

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
/** 当前周期的日均值在切换时间范围时同步更新。 */
const average = computed(() => {
  const total = series.value.reduce((sum, day) => sum + day[metric.value], 0);
  return (total / days.value).toLocaleString(locale.value, { maximumFractionDigits: 1 });
});
/** 全站排行只对副本排序，不打乱快速启动。 */
const ranked = computed(() => props.sites.map(site => ({
  id: site.id, label: site.name, visitors: traffic.today.get(site.id)?.visitors ?? 0,
  views: traffic.today.get(site.id)?.views ?? 0,
})).sort((a, b) => b[metric.value] - a[metric.value]));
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
  <TrafficChart :series="series" :metric="metric" />
  <TrafficTable :rows="aggregate ? ranked : series" :aggregate="aggregate" />
</template>

<style scoped>
.traffic-heading { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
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
  border-radius: var(--radius);
  text-align: left;
  font-size: .87rem;
  color: var(--muted-foreground);
  transition: background-color var(--motion-color), border-color var(--motion-color);
}
.summaries button:hover { border-color: var(--border); }
.summaries strong { font-size: 1.6rem; color: var(--foreground); font-weight: 610; }
.summaries button[data-state="checked"] { background: var(--selection); border-color: var(--ring); }
.summaries button[data-state="checked"], .summaries button[data-state="checked"] strong { color: var(--highlight); }
</style>
