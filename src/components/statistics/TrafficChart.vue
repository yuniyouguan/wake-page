<script setup lang="ts">
import { computed, ref, useId, watch } from "vue";
import { useI18n } from "vue-i18n";
import type { Metric, TrafficRow } from "@/features/statistics/metrics";

const props = defineProps<{ series: TrafficRow[]; metric: Metric }>();
const { t } = useI18n();
const days = computed(() => props.series.length);
/** 在图表内指向的日期，默认今天。 */
const cursor = ref(days.value - 1);
/** 折线下方的独立渐变，避免多实例引用其他图表。 */
const fillId = useId();

/** 明细由新到旧，图表的横轴由旧到新。 */
const dailyValues = computed(() => props.series.map(day => day[props.metric]).reverse());
const selected = computed(() => props.series[days.value - 1 - cursor.value]);
/** 日期从左至右排列，纵坐标顶部保留指示点的半径。 */
const points = computed(() => {
  const peak = Math.max(1, ...dailyValues.value);
  return dailyValues.value.map((value, index) => ({
    x: index * 360 / (days.value - 1), y: 124 - 112 * value / peak,
  }));
});
/** 折线与填充共享同一路径。 */
const line = computed(() => points.value.map(point => point.x + "," + point.y).join(" "));

/** 将水平指针位置吸附到最近的一天。 */
function inspect(event: PointerEvent) {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
  const fraction = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
  cursor.value = Math.round(fraction * (days.value - 1));
}

watch(days, count => { cursor.value = count - 1; });
</script>

<template>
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
</template>

<style scoped>
.readout { font-size: .86rem; color: var(--muted-foreground); }
.readout b { color: var(--foreground); padding-left: 4px; }
.chart { margin: 4px 5px 0; color: var(--highlight); cursor: crosshair; }
.chart svg { display: block; width: 100%; overflow: visible; }
.chart:focus-visible { outline: 2px solid var(--ring); outline-offset: 3px; }
.timeline { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 22px; }
.empty-chart { padding: 44px 0; text-align: center; }
</style>
