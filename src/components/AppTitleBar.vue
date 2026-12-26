<script setup lang="ts">
/** @file 自绘标题栏。空白区域交给 Tauri 拖动，交互控件独立接收鼠标事件。 */
import { Check, Copy, LayoutGrid, Moon, Search, Settings, Sun } from "@lucide/vue";
import {
  DropdownMenuItem, DropdownMenuSeparator, RadioGroupItem, RadioGroupRoot, Separator,
} from "reka-ui";
import { nextTick, onMounted, onUnmounted } from "vue";
import { useI18n } from "vue-i18n";
import { RouterLink } from "vue-router";
import AppMenu from "@/components/AppMenu.vue";
import SelectionPill from "@/components/SelectionPill.vue";
import WindowControls from "@/components/WindowControls.vue";
import { Button } from "@/components/ui/button";
import { type Theme, usePreferencesStore } from "@/stores/preferences";
import { useSitesStore } from "@/stores/sites";

/** 标题栏翻译和偏好。 */
const { t } = useI18n();
/** 语言及主题偏好。 */
const preferences = usePreferencesStore();
/** 打开共享的网站搜索窗口。 */
const sites = useSitesStore();
/** 主题选项使用同一组按钮，支持方向键选择。 */
const themes = { light: Sun, dark: Moon };
/** 在任何语言界面中保留语言自己的写法。 */
const languages = { "zh-CN": "简体中文", en: "English" };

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

/** 在任一页面使用快捷键搜索。 */
function handleSearchKey(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k" && !sites.dialog) {
    event.preventDefault();
    sites.dialog = "search";
  }
}

onMounted(() => window.addEventListener("keydown", handleSearchKey));
onUnmounted(() => window.removeEventListener("keydown", handleSearchKey));
</script>

<template>
  <header class="title-bar" data-tauri-drag-region>
    <div class="brand" :title="t('app.name')">
      <img src="/wakepage.svg" alt="" />
      <span>WakePage</span>
    </div>

    <nav class="segments" :aria-label="t('app.nav')">
      <SelectionPill :value="$route.path" />
      <RouterLink to="/" :aria-label="t('nav.home')" :title="t('nav.home')">
        <LayoutGrid /><span>{{ t("nav.home") }}</span>
      </RouterLink>
      <RouterLink to="/sites" :aria-label="t('nav.sites')" :title="t('nav.sites')">
        <Copy /><span>{{ t("nav.sites") }}</span>
      </RouterLink>
    </nav>

    <div class="title-tools" data-tauri-drag-region>
      <Button
        class="search-sites" variant="ghost" size="icon-lg" :title="t('app.search') + ' (Ctrl+K)'"
        :aria-label="t('app.search')" aria-keyshortcuts="Control+K" @click="sites.dialog = 'search'"
      >
        <Search />
      </Button>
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
      <AppMenu>
        <template #trigger>
          <Button class="settings" variant="ghost" size="icon-lg" :title="t('app.settings')" :aria-label="t('app.settings')">
            <Settings />
          </Button>
        </template>
        <small>{{ t("app.language") }}</small>
        <DropdownMenuItem
          v-for="(label, language) in languages" :key="language" :lang="language"
          @select="preferences.setLocale(language)"
        >
          {{ label }} <Check v-if="preferences.locale === language" class="ml-auto" />
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem @select="preferences.setTheme(null)">
          {{ t("app.follow") }} <Check v-if="!preferences.selectedTheme" />
        </DropdownMenuItem>
      </AppMenu>
      <Separator orientation="vertical" decorative class="caption-divider" />
      <WindowControls />
    </div>
  </header>
</template>

<style scoped>
.title-bar {
  height: 48px;
  padding: 0 var(--gutter);
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  flex: none;
}
.brand, nav, nav a, .title-tools, .themes { display: flex; align-items: center; }
.brand {
  pointer-events: none;
  gap: .47rem;
  font-size: 1.21rem;
  font-weight: 680;
  letter-spacing: -.04em;
}
.brand img { width: 2.25rem; }
nav {
  --pill-color: var(--nav-active);
  --pill-inset: 2px;
  background: var(--nav-track);
  border-radius: 3rem;
  padding: var(--pill-inset);
  box-shadow: inset 0 0 0 1px var(--border);
}
nav a {
  justify-content: center;
  gap: .48rem;
  padding: 0 1.18rem;
  height: 2.1rem;
  border-radius: inherit;
  font-size: .93rem;
  font-weight: 500;
  white-space: nowrap;
}
nav a:not(.router-link-active):hover { background: var(--hover); }
nav a.router-link-active { color: white; }
nav svg { width: 1.08rem; height: 1.08rem; }
.title-tools {
  height: 100%;
  gap: .27rem;
  justify-self: end;
  margin-right: calc(-1 * var(--gutter));
}
.title-tools :deep([data-slot="button"] svg) { width: 1.17rem; height: 1.17rem; }
.settings svg { transition: rotate var(--motion-panel) var(--ease-out-soft); }
.settings[aria-expanded="true"] svg { rotate: 45deg; }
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
.caption-divider { width: 1px; height: 1.1rem; margin-left: .4rem; background: currentColor; opacity: .18; }
@media (max-width: 1000px) {
  .title-bar { grid-template-columns: 1fr auto auto; gap: 1.2rem; }
  nav a { padding: 0 1rem; }
}
@media (max-width: 820px) {
  .title-bar { padding-right: .15rem; gap: .55rem; }
  .brand { font-size: 1.18rem; gap: .35rem; }
  .brand img { width: 2.35rem; }
  .title-tools { gap: .12rem; margin-right: 0; }
  .themes { margin: 0; }
  nav a { padding: 0 .85rem; }
}
@media (max-width: 700px) {
  .brand span, .caption-divider { display: none; }
  .title-bar { padding-left: .6rem; }
}
@media (max-width: 579px) {
  .title-bar { grid-template-columns: 1fr auto; height: auto; padding: .5rem .5rem 0; }
  nav { grid-column: 1 / -1; grid-row: 2; justify-self: center; }
}
@media (max-width: 389px) {
  .title-bar { padding-inline: .15rem; }
  .themes button { width: 1.8rem; }
  .title-tools { gap: 0; }
}
</style>
