<script setup lang="ts">
/** @file 两页共享首次使用说明，实际登记由页头的添加入口完成。 */
import { FolderOpen } from "@lucide/vue";
import { useI18n } from "vue-i18n";
import { desktop } from "@/lib/desktop";

/** 浏览器预览只说明如何进入桌面端。 */
const { t } = useI18n();
</script>

<template>
  <div class="library-empty">
    <span aria-hidden="true"><FolderOpen /></span>
    <h2>{{ t("home.emptySites") }}</h2>
    <p>{{ t(desktop ? "home.firstStep" : "inspection.desktop") }}</p>
  </div>
</template>

<style scoped>
.library-empty {
  display: grid;
  justify-items: center;
  align-content: center;
  gap: 8px;
  min-height: clamp(200px, 52dvh, 520px);
  color: var(--muted-foreground);
  text-align: center;
}
.library-empty > span {
  display: grid;
  place-items: center;
  width: 52px;
  aspect-ratio: 1;
  margin-bottom: 8px;
  border-radius: var(--panel-radius);
  background: var(--selection);
  color: var(--highlight);
}
.library-empty svg { width: 26px; height: 26px; stroke-width: 1.6; }
.library-empty h2 { color: var(--foreground); font-size: 1.08rem; }
.library-empty p { font-size: .91rem; max-width: 34rem; }
</style>
