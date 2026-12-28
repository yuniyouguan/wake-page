<script setup lang="ts">
/** @file 无边框桌面窗口的系统按钮。浏览器预览仅展示外观，不调用原生接口。 */
import { Copy, Minus, Square, X } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { desktop } from "@/lib/desktop";
import { useDesktopStore } from "@/stores/desktop";

/** 窗口操作提示。 */
const { t } = useI18n();
/** 系统窗口状态和托盘就绪状态决定按钮的图标及提示。 */
const shell = useDesktopStore();
shell.watchWindow();
/** 窗口动作与图标一一对应，按钮提示和无障碍名称共用同一份文案。 */
const controls = computed(() => [
  { action: "minimize", icon: Minus, label: t("app.minimize") },
  {
    action: "toggleMaximize",
    icon: shell.maximized ? Copy : Square,
    label: t(shell.maximized ? "app.restore" : "app.maximize"),
  },
  { action: "close", icon: X, label: t(shell.trayReady ? "tray.hide" : "app.close") },
] as const);
</script>

<template>
  <div class="caption-buttons">
    <button
      v-for="{ action, icon, label } in controls" :key="action"
      :disabled="!desktop" :title="label" :aria-label="label" @click="shell.controlWindow(action)"
    >
      <component :is="icon" />
    </button>
  </div>
</template>

<style scoped>
.caption-buttons {
  display: flex;
  align-items: stretch;
  height: 100%;
  margin-left: .18rem;
}
.caption-buttons button {
  display: grid;
  place-items: center;
  width: 3.05rem;
  transition: background-color var(--motion-color), color var(--motion-color);
}
.caption-buttons button:hover:enabled { background: var(--hover); }
.caption-buttons button:last-child:hover:enabled { background: #c42b1c; color: white; }
/* 原生操作的热区始终不变，只收缩按钮内的图标。 */
.caption-buttons svg { width: 1.05rem; height: 1.05rem; transition: scale var(--motion-control) var(--ease-out-soft); }
.caption-buttons button:enabled:active svg { scale: .84; transition-duration: var(--motion-press); }
.caption-buttons button:nth-child(2) svg { width: .83rem; height: .83rem; stroke-width: 2; }
@media (max-width: 820px) {
  .caption-buttons { margin-left: .15rem; }
  .caption-buttons button { width: 34px; }
}
</style>
