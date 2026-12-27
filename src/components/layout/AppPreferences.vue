<script setup lang="ts">
/** @file 现有语言和外观菜单内提供应用诊断，不占用额外的标题栏宽度。 */
import { Check, Globe, ScrollText } from "@lucide/vue";
import { DropdownMenuItem, DropdownMenuSeparator } from "reka-ui";
import { useI18n } from "vue-i18n";
import AppMenu from "@/components/common/AppMenu.vue";
import { Button } from "@/components/ui/button";
import { desktop } from "@/lib/desktop";
import { usePreferencesStore } from "@/stores/preferences";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 当前界面文案。 */
const { t } = useI18n();
/** 当前语言与主题选择。 */
const preferences = usePreferencesStore();
/** 独立于数据库的诊断查看入口。 */
const panels = useSitePanelsStore();
/** 用语言自己的名称展示可选语言。 */
const languages = { "zh-CN": "简体中文", en: "English" };
</script>

<template>
  <AppMenu>
    <template #trigger>
      <Button class="settings" variant="ghost" size="icon-lg" :title="t('app.settings')" :aria-label="t('app.settings')">
        <Globe />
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
    <template v-if="desktop">
      <DropdownMenuSeparator />
      <DropdownMenuItem @select="panels.utility = 'diagnostics'">
        <ScrollText />{{ t("logs.app") }}
      </DropdownMenuItem>
    </template>
  </AppMenu>
</template>
