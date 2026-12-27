<script setup lang="ts">
/** @file 运行记录使用事件发生时的端口、命令和时间。 */
import { ScrollText } from "@lucide/vue";
import { useI18n } from "vue-i18n";
import type { Site } from "@/features/sites/types";

/** 当前站点日志。 */
defineProps<{ site: Site }>();
/** 程序输出随界面语言切换。 */
const { t, locale } = useI18n();
</script>

<template>
  <div v-if="!site.logs.length" class="no-logs">
    <ScrollText />
    <h3>{{ t("detail.noLogs") }}</h3>
    <p class="subtle">{{ t("detail.logHint") }}</p>
  </div>
  <ol v-else class="logs" role="log" :aria-label="t('detail.logs')">
    <li v-for="(log, index) in site.logs" :key="index" :data-event="log.event">
      <time>{{ new Date(log.time).toLocaleTimeString(locale, { hour12: false }) }}</time>
      <span>{{ t("logEvents." + log.event, { value: log.value === "" ? t("detail.builtin") : log.value }) }}</span>
    </li>
  </ol>
</template>

<style scoped>
.no-logs { display: grid; justify-items: center; gap: 6px; padding: 12vh 0; }
.no-logs svg { width: 28px; height: 28px; color: var(--muted-foreground); margin-bottom: 4px; }
.logs {
  background: var(--background);
  border-radius: var(--panel-radius);
  padding: 12px;
  user-select: text;
  font: .86rem/1.65 Consolas, monospace;
}
li { display: flex; align-items: baseline; gap: 12px; padding-block: 4px; }
time { color: var(--muted-foreground); white-space: nowrap; }
li span { overflow-wrap: anywhere; }
li[data-event="ready"] span { color: var(--highlight); }
li[data-event="busy"] span { color: var(--destructive); }
</style>
