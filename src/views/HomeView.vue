<script setup lang="ts">
/** @file 唤页首页，提供中英文切换入口。 */
import { Languages } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { usePreferencesStore } from "@/stores/preferences";

const { t } = useI18n();
const preferences = usePreferencesStore();

/** 按钮始终用目标语言显示名称，方便用户切回熟悉的语言。 */
const nextLocale = computed(() => preferences.locale === "zh-CN" ? "en" : "zh-CN");
</script>

<template>
  <main class="flex min-h-dvh flex-col items-center justify-center px-6 py-12 text-center">
    <img src="/wakepage.svg" alt="" class="size-20" />
    <h1 class="mt-5 text-3xl font-semibold tracking-tight">{{ t("app.name") }}</h1>
    <p class="mt-2 text-muted-foreground">{{ t("app.description") }}</p>
    <Button
      class="mt-7"
      variant="outline"
      :title="t('app.switchLanguage')"
      @click="preferences.setLocale(nextLocale)"
    >
      <Languages data-icon="inline-start" aria-hidden="true" />
      <span :lang="nextLocale">{{ t("app.otherLanguage") }}</span>
    </Button>
  </main>
</template>
