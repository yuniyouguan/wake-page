<script setup lang="ts">
/** @file 保留跨页面的窗口标题栏，管理内容切换并同步系统外观与应用偏好。 */
import { useTimeoutFn } from "@vueuse/core";
import { computed, nextTick, onUnmounted, shallowRef, watch, watchEffect } from "vue";
import { useI18n } from "vue-i18n";
import { RouterView, useRouter, type RouteLocationNormalizedLoaded } from "vue-router";
import AppTitleBar from "@/components/AppTitleBar.vue";
import SiteDialogs from "@/components/SiteDialogs.vue";
import { ScrollArea } from "@/components/ui/scroll-area";
import { systemTheme, usePreferencesStore } from "@/stores/preferences";

/** 当前设备的语言与主题。 */
const preferences = usePreferencesStore();
/** 页面标题和全局翻译使用相同的活动语言。 */
const { locale, t } = useI18n();
/** 当前路由包含统计筛选参数，只有路径变化才切换页面。 */
const { currentRoute } = useRouter();
/** 仅在切页期间保留旧视口，快速切回时复用原节点，让 CSS 从当前位置折返。 */
const leavingRoute = shallowRef<RouteLocationNormalizedLoaded>();
/** 固定两页的挂载顺序，防止反向切换时移动 DOM 节点导致浏览器重启动画。 */
const pages = computed(() => {
  const active = currentRoute.value;
  const previous = leavingRoute.value;
  if (!previous) return [active];
  return active.name === "home" ? [active, previous] : [previous, active];
});
/** 内容区位移时长，旧视口随动效一起结束。 */
const pageDuration = 210;
/** 再次跳转时重新计时，组件卸载时自动取消清理任务。 */
const { start: scheduleRelease } = useTimeoutFn(() => {
  leavingRoute.value = undefined;
}, pageDuration, { immediate: false });

watch(currentRoute, async (to, from) => {
  if (!from.name || from.path === to.path) return;
  const fromContent = document.activeElement?.closest(".page-scroll, .app-menu");
  leavingRoute.value = from;
  await nextTick();
  scheduleRelease();
  // 从「查看全部」或网站菜单跳转时，把即将随旧页面消失的焦点交给目标导航。
  if (fromContent) {
    document.querySelector<HTMLElement>('.title-bar nav [aria-current="page"]')?.focus({ preventScroll: true });
  }
});

/** 自动模式下立即响应系统主题变化。 */
function syncAppearance() {
  preferences.systemDark = systemTheme.matches;
}

systemTheme.addEventListener("change", syncAppearance);
onUnmounted(() => systemTheme.removeEventListener("change", syncAppearance));

watchEffect(() => {
  locale.value = preferences.locale;
  document.documentElement.lang = preferences.locale;
  document.documentElement.classList.toggle("dark", preferences.theme === "dark");
  document.title = t("app.name");
});
</script>

<template>
  <AppTitleBar />
  <ScrollArea
    v-for="page in pages" :key="page.path" type="auto"
    class="page-scroll" :class="{ switching: leavingRoute }" :data-page="page.name"
    :inert="page.path !== currentRoute.path" :style="{ '--motion-page': pageDuration + 'ms' }"
  >
    <main class="page">
      <RouterView :route="page" />
    </main>
  </ScrollArea>
  <SiteDialogs />
</template>
