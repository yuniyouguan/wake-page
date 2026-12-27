<script setup lang="ts">
/** @file 保留跨页面的窗口标题栏，管理内容切换并同步系统外观与应用偏好。 */
import { useTimeoutFn } from "@vueuse/core";
import { computed, nextTick, shallowRef, watch, watchEffect } from "vue";
import { useI18n } from "vue-i18n";
import { RouterView, useRouter, type RouteLocationNormalizedLoaded } from "vue-router";
import AppNotice from "@/components/layout/AppNotice.vue";
import AppTitleBar from "@/components/layout/AppTitleBar.vue";
import { ScrollArea } from "@/components/ui/scroll-area";
import { useLibrarySync } from "@/composables/useLibrarySync";
import { useSystemTray } from "@/composables/useSystemTray";
import SiteDialogs from "@/features/panels/SiteDialogs.vue";
import SiteDrawer from "@/features/site-details/SiteDrawer.vue";
import UtilityDialog from "@/features/panels/UtilityDialog.vue";
import { useSitesStore } from "@/features/sites/store";
import { desktop } from "@/lib/desktop";
import { usePreferencesStore } from "@/stores/preferences";

/** 当前设备的语言与主题。 */
const preferences = usePreferencesStore();
/** 页面标题和全局翻译使用相同的活动语言。 */
const { locale, t } = useI18n();

watchEffect(() => {
  locale.value = preferences.locale;
  document.documentElement.lang = preferences.locale;
  document.documentElement.classList.toggle("dark", preferences.theme === "dark");
  document.title = t("app.name");
});

/** 原生事件在页面之外订阅，切页期间只有一份数据源。 */
const sites = useSitesStore();
useLibrarySync();

/** 同步初始语言后再创建托盘，避免先显示默认语言。 */
const trayReady = useSystemTray();
/** 按路由声明顺序确定滑动方向，设置入口位于两个主页面右侧。 */
const { currentRoute, options } = useRouter();
/** 固定新旧视口的挂载顺序，快速反向切换时无需移动 DOM。 */
const pageOrder = options.routes.map(route => route.name);
/** 仅在切页期间保留旧视口，快速切回时复用原节点，让 CSS 从当前位置折返。 */
const leavingRoute = shallowRef<RouteLocationNormalizedLoaded>();
/** 切换期间左侧页面始终排在前面。 */
const pages = computed(() => {
  const active = currentRoute.value;
  const previous = leavingRoute.value;
  if (!previous) return [active];
  return pageOrder.indexOf(active.name) < pageOrder.indexOf(previous.name)
    ? [active, previous] : [previous, active];
});
/** 网站库加载失败时仍能从设置页查看独立的应用日志。 */
const showLibrary = computed(() => !desktop || (sites.ready && (!sites.problem || sites.items.length > 0)));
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
    document.querySelector<HTMLElement>('.title-bar [aria-current="page"]')?.focus({ preventScroll: true });
  }
});
</script>

<template>
  <AppTitleBar :tray-ready="trayReady" />
  <ScrollArea
    v-for="page in pages" :key="page.path" type="auto"
    class="page-scroll" :class="{ switching: leavingRoute }" :data-page="page.name"
    :inert="page.path !== currentRoute.path" :style="{ '--motion-page': pageDuration + 'ms' }"
  >
    <main class="page">
      <template v-if="page.name !== 'settings'">
        <p v-if="desktop && !sites.ready" role="status" class="py-12 text-center text-muted-foreground">
          {{ t("home.loading") }}
        </p>
        <div v-else-if="sites.problem" class="surface flex items-center gap-3 p-4" role="alert">
          <span>{{ sites.problem }}</span>
          <button class="text-action shrink-0" @click="sites.reload">{{ t("sites.retry") }}</button>
        </div>
      </template>
      <RouterView v-if="page.name === 'settings' || showLibrary" :route="page" />
    </main>
  </ScrollArea>
  <SiteDialogs />
  <SiteDrawer />
  <UtilityDialog />
  <AppNotice />
</template>
