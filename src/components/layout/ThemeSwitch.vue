<script setup lang="ts">
/** @file 从所选图标扩散切换主题，使用同一个原生视图过渡衔接新旧画面。 */
import { Moon, Sun } from "@lucide/vue";
import { RadioGroupItem, RadioGroupRoot } from "reka-ui";
import { nextTick } from "vue";
import { useI18n } from "vue-i18n";
import SelectionPill from "@/components/common/SelectionPill.vue";
import { type Theme, usePreferencesStore } from "@/stores/preferences";

/** 当前语言和本地主题偏好。 */
const { t } = useI18n();
/** 主题设置包括跟随系统。 */
const preferences = usePreferencesStore();
/** 主题选项使用同一组按钮，支持方向键选择。 */
const themes = { light: Sun, dark: Moon };
/** 用所选按钮的中心作为扩散起点，鼠标和方向键切换时保持一致。 */
async function switchTheme(theme: Theme, event: MouseEvent) {
  if (theme === preferences.theme || !document.startViewTransition) {
    preferences.setTheme(theme);
    return;
  }

  const button = event.currentTarget as HTMLElement;
  const bounds = button.getBoundingClientRect();
  const x = bounds.left + bounds.width / 2;
  const y = bounds.top + bounds.height / 2;
  // 半径覆盖距离按钮最远的窗口角落，避免在动画结束时残留旧配色。
  const radius = Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y));
  const root = document.documentElement;
  const transition = document.startViewTransition(() => {
    // 只保留旧主题快照，让新页面继续接收点击和键盘操作。
    root.style.viewTransitionName = "none";
    preferences.setTheme(theme);
    // 在浏览器截取新画面前，等待 App.vue 同步根元素的主题和选中状态。
    return nextTick();
  });

  try {
    await transition.ready;
  } catch {
    // 连续切换或调整窗口可能跳过本次动画，主题更新仍由浏览器执行。
    return;
  } finally {
    root.style.removeProperty("view-transition-name");
  }
  // 图标在圆心轻微回弹，随扩散一起启动，先于整个窗口完成切换。
  const rotation = theme === "light" ? -90 : 45;
  button.querySelector("svg")?.animate(
    { transform: [`rotate(${rotation}deg) scale(.5)`, "rotate(0deg) scale(1)"] },
    { duration: 420, easing: "cubic-bezier(.22, 1.55, .42, 1)" },
  );
  const origin = `${x}px ${y}px`;
  root.animate(
    { "--theme-origin": [origin, origin], "--theme-radius": ["0px", `${Math.ceil(radius) + 1}px`] },
    {
      pseudoElement: "::view-transition-old(root)",
      duration: 560,
      easing: "cubic-bezier(.36, .04, .25, 1)",
      // 保持旧快照完全透明，直到浏览器移除它，避免遮罩提前复位闪回一帧。
      fill: "forwards",
    },
  );
}
</script>

<template>
  <RadioGroupRoot
    :model-value="preferences.theme" orientation="horizontal" class="segments themes"
    :aria-label="t('app.theme')"
  >
    <SelectionPill :value="preferences.theme" />
    <RadioGroupItem
      v-for="(icon, theme) in themes" :key="theme" :value="theme"
      :title="t('app.' + theme)" :aria-label="t('app.' + theme)"
      @select.prevent="switchTheme(theme, $event.detail.originalEvent)"
    >
      <component :is="icon" />
    </RadioGroupItem>
  </RadioGroupRoot>
</template>

<style scoped>
.themes { display: flex; align-items: center; }
.themes {
  --pill-color: var(--switch-active);
  /* 外框和滑块使用同心圆角，1px 描边内再留 1px，避免分数像素让一侧贴边。 */
  --pill-inset: 2px;
  background: var(--switch-track);
  border-radius: 2rem;
  box-shadow: inset 0 0 0 1px var(--border);
  padding: var(--pill-inset);
  margin: 0 .25rem;
}
.themes button {
  width: 28px;
  height: 22px;
  display: grid;
  place-items: center;
  border-radius: inherit;
}
.themes button[data-state="unchecked"]:hover { background: var(--hover); }
.themes button[data-state="checked"] { color: var(--switch-text); }
@media (max-width: 820px) {
  .themes { margin: 0; }
}
@media (max-width: 389px) {
  .themes button { width: 1.8rem; }
}
</style>
