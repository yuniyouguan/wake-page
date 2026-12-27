<script setup lang="ts">
/** @file 仅在打开运行日志时读取最近事件。按实际运行 ID 区分失败重试和正常启动。 */
import { invoke } from "@tauri-apps/api/core";
import { Check, ChevronDown } from "@lucide/vue";
import { useAsyncState, useThrottleFn } from "@vueuse/core";
import { DropdownMenuItem } from "reka-ui";
import { computed, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import AppMenu from "@/components/common/AppMenu.vue";
import LogViewer from "@/components/common/LogViewer.vue";
import type { Change } from "@/composables/useLibrarySync";
import { appWindow } from "@/lib/desktop";
import { explain } from "@/lib/issues";

/** 不在日志里复制网站、浏览器或文件系统信息。 */
interface RunEvent {
  /** 跨重启保留的启动批次。 */
  runId: string;
  /** 记录时间。 */
  time: number;
  /** 原生端确定的日志级别。 */
  level: string;
  /** 本次就绪或故障码。 */
  code: string;
  /** 当时实际使用的端口。 */
  port: number;
  /** 每个运行中的服务名。 */
  serviceKey: string;
}

/** 历史仅依赖网站 ID。 */
const props = defineProps<{ id: string }>();
/** 使用当前语言翻译历史事件。 */
const { t, te, locale } = useI18n();
/** 最近一次成功读取的事件。 */
const { state: events, error, executeImmediate: reload } = useAsyncState(
  () => invoke<RunEvent[]>("site_logs", { id: props.id }), [], { resetOnExecute: false },
);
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

/** 只清理已结束的历史，进行中的批次继续接收新事件。 */
async function clear() {
  await invoke("clear_site_history", { id: props.id });
  await reload();
}

/** 连续启动事件合并为一次读取。 */
const refresh = useThrottleFn(reload, 120, true);
/** 关闭日志视图后卸载监听，不在工作台预加载日志正文。 */
const subscription = appWindow?.listen<Change>("library-changed", ({ payload }) => {
  if (payload === "history") void refresh();
});
onUnmounted(async () => (await subscription)?.());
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
  <LogViewer :lines="lines" :error="error ? explain(error) : ''" :clear="clear" :warning="t('logs.clearRuns')" @retry="reload" />
  <p class="subtle mt-3">{{ t("logs.retention") }}</p>
</template>
