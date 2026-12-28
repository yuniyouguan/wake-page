<script setup lang="ts">
import { Check } from "@lucide/vue";
import { useTimeoutFn } from "@vueuse/core";
import { DialogDescription, DialogTitle } from "reka-ui";
import { useI18n } from "vue-i18n";

defineProps<{ name: string; created: boolean }>();
const emit = defineEmits<{ dismiss: [] }>();
const { t } = useI18n();

// 提前关闭或切到别的弹窗时，计时器随组件释放。
useTimeoutFn(() => emit("dismiss"), 1200);
</script>

<template>
  <div class="add-result" role="status">
    <span aria-hidden="true"><Check /></span>
    <div class="min-w-0">
      <DialogTitle>{{ t(created ? "inspection.added" : "inspection.existing") }}</DialogTitle>
      <DialogDescription class="truncate">{{ name }}</DialogDescription>
    </div>
  </div>
</template>

<style scoped>
.add-result { display: flex; align-items: center; gap: 12px; padding-right: 28px; }
.add-result h2 { font-size: 1.07rem; padding: 0; }
.add-result p { margin-top: 2px; }
.add-result > span {
  display: grid;
  place-items: center;
  flex: none;
  width: 32px;
  height: 32px;
  border-radius: 50%; corner-shape: round;
  background: var(--primary);
  color: var(--primary-foreground);
  animation: result-check var(--motion-panel) var(--ease-rebound) var(--motion-step) backwards;
}
.add-result svg { width: 18px; height: 18px; stroke-width: 2.5; }
/* Lucide 的勾从右上起笔，反向描边让短笔画先出现。 */
.add-result :deep(svg path) {
  stroke-dasharray: 23;
  animation: draw-check var(--motion-panel) ease-out calc(3 * var(--motion-step)) backwards;
}
@keyframes result-check { from { scale: .72; } }
@keyframes draw-check { from { stroke-dashoffset: -23; } to { stroke-dashoffset: 0; } }
</style>
