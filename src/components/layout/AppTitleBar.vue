<script setup lang="ts">
/** @file 自绘标题栏。空白区域交给 Tauri 拖动，交互控件独立接收鼠标事件。 */
import { Copy, LayoutGrid, Search, Settings } from "@lucide/vue";
import { Separator } from "reka-ui";
import { useI18n } from "vue-i18n";
import { RouterLink } from "vue-router";
import ThemeSwitch from "@/components/layout/ThemeSwitch.vue";
import SelectionPill from "@/components/common/SelectionPill.vue";
import WindowControls from "@/components/layout/WindowControls.vue";
import { Button } from "@/components/ui/button";
import SkillInstallButton from "@/features/skill/SkillInstallButton.vue";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 原生托盘状态用于同步关闭按钮的实际行为。 */
defineProps<{
  /** 托盘创建成功后，关闭改为收起窗口。 */
  trayReady: boolean;
}>();

/** 标题栏翻译和偏好。 */
const { t } = useI18n();
/** 打开共享的网站搜索窗口。 */
const panels = useSitePanelsStore();
/** 按路由名生成导航，链接与对应的翻译键使用同一标识。 */
const navigation = { home: LayoutGrid, sites: Copy };
</script>

<template>
  <header class="title-bar" data-tauri-drag-region>
    <div class="brand" :title="t('app.name')">
      <img src="/wakepage.svg" alt="" />
      <span>WakePage</span>
    </div>

    <nav class="segments" :aria-label="t('app.nav')">
      <SelectionPill v-if="$route.name !== 'settings'" :value="$route.path" />
      <RouterLink
        v-for="(icon, name) in navigation" :key="name" :to="{ name }"
        :aria-label="t('nav.' + name)" :title="t('nav.' + name)"
      >
        <component :is="icon" /><span>{{ t("nav." + name) }}</span>
      </RouterLink>
    </nav>

    <div class="title-tools" data-tauri-drag-region>
      <SkillInstallButton />
      <Button
        class="search-sites" data-dialog-trigger="search" variant="ghost" size="icon-lg" :title="t('app.search') + ' (Ctrl+K)'"
        :aria-label="t('app.search')" aria-keyshortcuts="Control+K" @click="panels.showDialog('search')"
      >
        <Search />
      </Button>
      <ThemeSwitch />
      <Button as-child variant="ghost" size="icon-lg">
        <RouterLink class="settings" to="/settings" :title="t('app.settings')" :aria-label="t('app.settings')">
          <Settings />
        </RouterLink>
      </Button>
      <Separator orientation="vertical" decorative class="caption-divider" />
      <WindowControls :tray-ready="trayReady" />
    </div>
  </header>
</template>

<style scoped>
.title-bar {
  height: 48px;
  padding: 0 var(--gutter);
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  column-gap: 1.2rem;
  align-items: center;
  flex: none;
}
.brand, nav, nav a, .title-tools { display: flex; align-items: center; }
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
.settings[aria-current="page"] { background: var(--nav-track); color: var(--highlight); }
.settings svg { transition: rotate var(--motion-panel) var(--ease-out-soft); }
.settings:is(:hover, [aria-current="page"]) svg { rotate: 30deg; }
.caption-divider { width: 1px; height: 1.1rem; margin-left: .4rem; background: currentColor; opacity: .18; }
@media (max-width: 1000px) {
  .title-bar { grid-template-columns: 1fr auto auto; }
  nav a { padding: 0 1rem; }
}
@media (max-width: 820px) {
  .title-bar { padding-right: .15rem; gap: .55rem; }
  .brand { font-size: 1.18rem; gap: .35rem; }
  .brand img { width: 2.35rem; }
  .title-tools { gap: .12rem; margin-right: 0; }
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
  .title-tools { gap: 0; }
}
</style>
