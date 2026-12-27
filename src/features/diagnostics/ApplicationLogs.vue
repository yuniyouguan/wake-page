<script setup lang="ts">
/** @file 应用自身日志不依赖网站库，数据库初始化失败时也能查看。 */
import { invoke } from "@tauri-apps/api/core";
import { useAsyncState, useIntervalFn } from "@vueuse/core";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import LogViewer from "@/components/common/LogViewer.vue";
import { explain } from "@/lib/issues";

/** 诊断界面文案。 */
const { t } = useI18n();
/** 诊断面板可见时才获取有限的最近记录，保留上一次成功结果。 */
const { state, error, executeImmediate: reload } = useAsyncState(
  () => invoke<string[]>("application_logs"), [], { resetOnExecute: false },
);
/** 与网站运行事件复用筛选和导出。 */
const lines = computed(() => state.value.map(text => ({
  text, level: text.match(/\b(INFO|ERROR|WARN)\b/)?.[1].toLowerCase() ?? "info",
})));

/** 用户明确确认后清空应用自己的日志文件。 */
async function clear() {
  await invoke("clear_application_logs");
  await reload();
}

useIntervalFn(reload, 3000);
</script>

<template>
  <LogViewer :lines="lines" :error="error ? explain(error) : ''" :clear="clear" :warning="t('logs.clearApp')" @retry="reload" />
  <p class="mt-3 text-sm text-muted-foreground">{{ t("logs.rotation") }}</p>
</template>
