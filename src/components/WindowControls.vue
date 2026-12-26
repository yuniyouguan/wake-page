<script setup lang="ts">
/** @file 无边框桌面窗口的系统按钮。浏览器预览仅展示外观，不调用原生接口。 */
import { Copy, Minus, Square, X } from "@lucide/vue";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { onUnmounted, ref } from "vue";
import { useI18n } from "vue-i18n";

/** 窗口操作提示。 */
const { t } = useI18n();
/** 仅在桌面运行时访问当前窗口。 */
const appWindow = isTauri() ? getCurrentWindow() : null;
/** 兼容拖拽贴靠、双击标题栏和系统快捷键产生的状态变化。 */
const maximized = ref(false);

/** 系统完成窗口尺寸变更后刷新最大化图标。 */
async function syncMaximized() {
  if (appWindow) maximized.value = await appWindow.isMaximized();
}

if (appWindow) {
  void syncMaximized();
  const subscription = appWindow.onResized(syncMaximized);
  onUnmounted(() => { void subscription.then(unlisten => unlisten()); });
}
</script>

<template>
  <div class="caption-buttons">
    <button
      :disabled="!appWindow" :title="t('app.minimize')" :aria-label="t('app.minimize')"
      @click="appWindow?.minimize()"
    >
      <Minus />
    </button>
    <button
      :disabled="!appWindow" :title="t(maximized ? 'app.restore' : 'app.maximize')"
      :aria-label="t(maximized ? 'app.restore' : 'app.maximize')"
      @click="appWindow?.toggleMaximize()"
    >
      <Copy v-if="maximized" />
      <Square v-else />
    </button>
    <button
      :disabled="!appWindow" :title="t('app.close')" :aria-label="t('app.close')"
      @click="appWindow?.close()"
    >
      <X />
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
