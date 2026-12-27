<script setup lang="ts">
/** @file 活动窗口内统一的操作反馈。提示不抢焦点，也不覆盖页面操作。 */
import { CircleAlert, CircleCheck } from "@lucide/vue";
import { useNoticeStore } from "@/stores/notice";

/** 菜单和快捷操作的最新反馈。 */
const notice = useNoticeStore();
</script>

<template>
  <Teleport to="body">
    <Transition name="notice">
      <div v-if="notice.message" class="app-notice" :role="notice.failure ? 'alert' : 'status'">
        <CircleAlert v-if="notice.failure" class="text-destructive" />
        <CircleCheck v-else class="text-primary" />
        {{ notice.message }}
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.app-notice {
  position: fixed;
  z-index: 50;
  left: 50%;
  bottom: 24px;
  translate: -50% 0;
  display: flex;
  gap: 8px;
  align-items: center;
  width: max-content;
  max-width: min(80vw, 36rem);
  padding: 10px 16px;
  border: 1px solid var(--border);
  border-radius: var(--panel-radius);
  font-size: .92rem;
  background: var(--popover);
  box-shadow: var(--floating-shadow);
  pointer-events: none;
}
.notice-enter-active, .notice-leave-active { transition: all var(--motion-control) var(--ease-out-soft); }
.notice-enter-from, .notice-leave-to { opacity: 0; transform: translateY(6px); }
</style>
