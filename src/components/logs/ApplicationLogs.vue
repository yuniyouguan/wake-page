<script setup lang="ts">
/** @file 应用自身日志不依赖网站库，数据库初始化失败时也能查看。 */
import { DialogDescription, DialogTitle } from "reka-ui";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import LogViewer from "@/components/logs/LogViewer.vue";
import { useLogsStore } from "@/features/logs/store";
import { explain } from "@/lib/issues";

/** 诊断界面文案。 */
const { t } = useI18n();
/** 应用诊断可在网站库未就绪时独立工作。 */
const logs = useLogsStore();
/** 只订阅当前面板需要的日志。 */
const { entries, error, reload, clear } = logs.diagnostics();
/** 与网站运行事件复用筛选和导出。 */
const lines = computed(() => entries.value.map(text => ({
  text, level: text.match(/\b(INFO|ERROR|WARN)\b/)?.[1].toLowerCase() ?? "info",
})));
</script>

<template>
  <DialogTitle>{{ t("logs.app") }}</DialogTitle>
  <DialogDescription class="mb-4">{{ t("logs.description") }}</DialogDescription>
  <LogViewer
    :lines="lines" :error="error ? explain(error) : ''" :warning="t('logs.clearApp')"
    :clear="clear" @retry="reload"
  />
  <p class="mt-3 text-sm text-muted-foreground">{{ t("logs.rotation") }}</p>
</template>
