<script setup lang="ts">
/** @file 仅在打开运行日志时读取最近事件。按实际运行 ID 区分失败重试和正常启动。 */
import { Check, ChevronDown } from "@lucide/vue";
import { DropdownMenuItem } from "reka-ui";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import AppMenu from "@/components/common/AppMenu.vue";
import LogViewer from "@/components/logs/LogViewer.vue";
import { useLogsStore } from "@/features/logs/store";
import { explain } from "@/lib/issues";

/** 历史仅依赖网站 ID。 */
const props = defineProps<{ id: string }>();
/** 使用当前语言翻译历史事件。 */
const { t, te, locale } = useI18n();
/** 当前抽屉按网站 ID 挂载自己的日志查询。 */
const logs = useLogsStore();
/** 筛选只影响展示，清理范围始终由原生端确定。 */
const { events, error, reload, clear } = logs.siteHistory(props.id);
/** 当前筛选的运行批次。 */
const selected = ref("");
/** 同一秒连续重试时使用 ID 尾部区分。 */
const runs = computed(() => {
  const labels = new Map<string, string>();
  for (const event of events.value) {
    if (!labels.has(event.runId)) labels.set(event.runId,
      new Date(event.time).toLocaleString(locale.value) + " · " + event.runId.slice(-6));
  }
  return [...labels].reverse();
});
/** 事件码可用于排障，浏览和导出使用相同的脱敏文本。 */
const lines = computed(() => events.value
  .filter(row => !selected.value || row.runId === selected.value)
  .map(row => {
    const key = "logEvents." + row.code;
    const message = te(key) ? t(key, { port: row.port }) : explain({ code: row.code });
    const stamp = new Date(row.time).toLocaleString(locale.value);
    const source = row.runId.slice(-6) + "/" + row.serviceKey;
    return { level: row.level, text: `${stamp}  [${source}]  ${row.code}\n${message}` };
  }));

/** 当前批次被清理后回到全部运行。 */
watch(runs, items => {
  if (selected.value && !items.some(([id]) => selected.value === id)) selected.value = "";
});
</script>

<template>
  <AppMenu align="start">
    <template #trigger>
      <button class="text-action mb-2">
        {{ runs.find(([id]) => id === selected)?.[1] ?? t("logs.runs") }}<ChevronDown />
      </button>
    </template>
    <DropdownMenuItem @select="selected = ''">{{ t("logs.runs") }}<Check v-if="!selected" class="ml-auto" /></DropdownMenuItem>
    <DropdownMenuItem v-for="[id, label] in runs" :key="id" @select="selected = id">
      {{ label }}<Check v-if="id === selected" class="ml-auto" />
    </DropdownMenuItem>
  </AppMenu>
  <LogViewer
    :lines="lines" :error="error ? explain(error) : ''" :warning="t('logs.clearRuns')"
    :clear="clear" @retry="reload"
  />
  <p class="subtle mt-3">{{ t("logs.retention") }}</p>
</template>
