<script setup lang="ts">
/** @file 卡片、列表和详情共用的状态标识，文字和指示灯由同一状态决定。 */
import { useI18n } from "vue-i18n";
import type { Status } from "@/features/runtime/types";

/** 当前网站。 */
defineProps<{ status: Status }>();
/** 运行状态文案。 */
const { t } = useI18n();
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
  border-radius: 50%; corner-shape: round;
  background: var(--offline);
}
.entry-status:is(.preparing, .starting, .stopping)::before {
  background: var(--primary);
  animation: phase .9s ease-in-out alternate infinite;
}
@keyframes phase { to { opacity: .32; } }
.entry-status.running::before { background: var(--online); }
.entry-status.failed { color: var(--destructive); }
.entry-status.failed::before { background: currentColor; }
</style>
