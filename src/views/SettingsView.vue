<script setup lang="ts">
/** @file 桌面应用设置。系统启动项以 Windows 为准，语言和外观沿用当前用户的偏好。 */
import { ArrowLeft, ChevronRight, CircleArrowUp, Languages, MonitorCog, Power, ScrollText } from "@lucide/vue";
import { useEventListener } from "@vueuse/core";
import { RadioGroupItem, RadioGroupRoot } from "reka-ui";
import { useI18n } from "vue-i18n";
import { useRouter } from "vue-router";
import SelectionPill from "@/components/common/SelectionPill.vue";
import SettingRow from "@/components/settings/SettingRow.vue";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import { useUpdatesStore } from "@/features/updates/store";
import type { Locale } from "@/i18n";
import { desktop } from "@/lib/desktop";
import { usePreferencesStore } from "@/stores/preferences";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 设置页与标题栏、托盘共用语言和主题。 */
const preferences = usePreferencesStore();
const updates = useUpdatesStore();
/** 应用日志在当前页打开，关闭后保留浏览位置。 */
const panels = useSitePanelsStore();
/** 设置项随选择即时翻译，语言名称始终使用原文。 */
const { t } = useI18n();
/** 已注册的界面语言。 */
const languages = { "zh-CN": "简体中文", en: "English" } satisfies Record<Locale, string>;
/** 返回来源页面时保留路径与查询参数。 */
const router = useRouter();

if (preferences.supportsStartup) {
  void preferences.syncStartup();
  useEventListener(window, "focus", () => preferences.syncStartup());
}

/** 浏览器直接访问设置链接时没有应用内来路，返回工作台。 */
function back() {
  if (router.options.history.state.back) router.back();
  else void router.replace("/");
}
</script>

<template>
  <div class="settings-page">
    <div class="flex items-center gap-2">
      <Button variant="ghost" size="icon" :aria-label="t('settings.back')" :title="t('settings.back')" @click="back">
        <ArrowLeft class="size-5" />
      </Button>
      <h1>{{ t("app.settings") }}</h1>
    </div>

    <section>
      <h2>{{ t("settings.startup") }}</h2>
      <div class="surface">
        <SettingRow
          :icon="Power" control="autostart" :title="t('settings.autoStart')"
          :hint="t(preferences.supportsStartup ? 'settings.autoStartHint' : 'settings.windowsOnly')"
          :error="preferences.startupError ? t('settings.startupError') : undefined"
        >
          <Button v-if="preferences.startupError" variant="outline" @click="preferences.syncStartup()">{{ t("sites.retry") }}</Button>
          <Switch
            v-else id="autostart" :model-value="preferences.autostart" :disabled="!preferences.supportsStartup"
            :aria-busy="preferences.syncingStartup" aria-describedby="autostart-hint"
            @update:model-value="preferences.syncStartup"
          />
        </SettingRow>
        <SettingRow
          v-if="updates.supported" :icon="CircleArrowUp" control="auto-update"
          :title="t('updates.automatic')" :hint="t('updates.automaticHint')"
        >
          <Switch
            id="auto-update" :model-value="updates.automatic" aria-describedby="auto-update-hint"
            @update:model-value="updates.setAutomatic"
          />
        </SettingRow>
      </div>
    </section>

    <section>
      <h2>{{ t("settings.appearance") }}</h2>
      <div class="surface">
        <SettingRow :icon="Languages" label-id="language-label" :title="t('app.language')">
          <RadioGroupRoot
            :model-value="preferences.locale" aria-labelledby="language-label"
            class="segments compact-tabs" orientation="horizontal"
          >
            <SelectionPill :value="preferences.locale" />
            <RadioGroupItem
              v-for="(label, language) in languages" :key="language" :lang="language" :value="language"
              @select="preferences.setLocale(language)"
            >
              {{ label }}
            </RadioGroupItem>
          </RadioGroupRoot>
        </SettingRow>
        <SettingRow :icon="MonitorCog" control="system-theme" :title="t('app.follow')" :hint="t('settings.followHint')">
          <Switch
            id="system-theme" :model-value="preferences.selectedTheme === null" aria-describedby="system-theme-hint"
            @update:model-value="follow => preferences.setTheme(follow ? null : preferences.theme)"
          />
        </SettingRow>
      </div>
    </section>

    <section v-if="desktop">
      <h2>{{ t("settings.diagnostics") }}</h2>
      <div class="surface">
        <SettingRow :icon="ScrollText" :title="t('logs.app')">
          <Button variant="ghost" @click="panels.showDialog('diagnostics')">
            {{ t("logs.view") }} <ChevronRight data-icon="inline-end" />
          </Button>
        </SettingRow>
      </div>
    </section>
  </div>
</template>

<style scoped>
.settings-page {
  width: min(100%, 54rem);
  margin-inline: auto;
  display: grid;
  gap: var(--section-gap);
  padding-bottom: var(--section-gap);
}
h2 { margin-bottom: 8px; font-size: 1rem; }
.surface { padding: 0 20px; }
@media (max-width: 700px), (max-height: 580px) {
  .settings-page { gap: 16px; padding-bottom: 12px; }
  .surface { padding-inline: 16px; }
}
</style>
