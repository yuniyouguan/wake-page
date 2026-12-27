<script setup lang="ts">
/** @file 卡片、列表和详情共用的状态标识，文字和指示灯由同一状态决定。 */
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import type { Site } from "@/features/sites/types";

/** 当前网站。 */
const { site } = defineProps<{ site: Site }>();
/** 运行状态文案。 */
const { t } = useI18n();
/** 启动失败时优先显示冲突状态，便于用户区分正常停止和需要重试的站点。 */
const status = computed(() => {
  if (site.failedPort) return "failed";
  return site.startedAt ? "running" : "stopped";
});
</script>

<template>
  <span class="entry-status" :class="status">{{ t("sites." + status) }}</span>
</template>

<style scoped>
.entry-status {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  white-space: nowrap;
  color: var(--muted-foreground);
}
.entry-status::before {
  content: "";
  width: .48rem;
  height: .48rem;
  border-radius: 50%;
  background: var(--offline);
}
.entry-status.running::before { background: var(--online); }
.entry-status.failed { color: var(--destructive); }
.entry-status.failed::before { background: currentColor; }
</style>
