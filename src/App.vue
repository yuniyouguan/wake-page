<script setup lang="ts">
/** @file 应用根组件，统一同步路由页面和文档的显示语言。 */
import { watchEffect } from "vue";
import { useI18n } from "vue-i18n";
import { RouterView } from "vue-router";
import { usePreferencesStore } from "@/stores/preferences";

const preferences = usePreferencesStore();
const { locale, t } = useI18n();

watchEffect(() => {
  locale.value = preferences.locale;
  document.documentElement.lang = preferences.locale;
  document.title = t("app.name");
});
</script>

<template>
  <RouterView />
</template>
