<script setup lang="ts">
import { watchEffect } from "vue";
import { useI18n } from "vue-i18n";
import AppNotice from "@/components/layout/AppNotice.vue";
import PageOutlet from "@/components/layout/PageOutlet.vue";
import AppDialog from "@/components/layout/dialogs/AppDialog.vue";
import AppTitleBar from "@/components/layout/title-bar/AppTitleBar.vue";
import SiteDrawer from "@/components/sites/details/SiteDrawer.vue";
import { useLibrarySync } from "@/composables/useLibrarySync";
import { useUpdatesStore } from "@/features/updates/store";
import { useDesktopStore } from "@/stores/desktop";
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
useLibrarySync();

/** 同步初始语言后再创建托盘，避免先显示默认语言。 */
useDesktopStore().watchTray();
const updates = useUpdatesStore();
if (updates.automatic) void updates.check();
</script>

<template>
  <AppTitleBar />
  <PageOutlet />
  <AppDialog />
  <SiteDrawer />
  <AppNotice />
</template>
