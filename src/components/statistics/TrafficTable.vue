<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { trafficMetrics, type TrafficRow } from "@/features/statistics/metrics";

defineProps<{ rows: TrafficRow[]; aggregate?: boolean }>();
const { t } = useI18n();
</script>

<template>
  <h3>{{ t(aggregate ? "traffic.bySite" : "traffic.byDay") }}</h3>
  <table>
    <thead>
      <tr>
        <th>{{ t(aggregate ? "sites.name" : "traffic.date") }}</th>
        <th v-for="key in trafficMetrics" :key="key">{{ t("traffic." + key) }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="item in rows" :key="item.id ?? item.label">
        <td class="truncate">{{ item.label }}</td>
        <td v-for="key in trafficMetrics" :key="key">{{ item[key] }}</td>
      </tr>
    </tbody>
  </table>
  <p class="subtle mt-3">{{ t("traffic.method") }}</p>
</template>

<style scoped>
table { width: 100%; margin-top: 6px; table-layout: fixed; font-size: .89rem; font-variant-numeric: tabular-nums; }
th, td { text-align: right; border-bottom: 1px solid var(--border); height: 36px; }
th { font-weight: 500; color: var(--muted-foreground); font-size: .86rem; }
th:first-child, td:first-child { text-align: left; width: 51%; }
</style>
