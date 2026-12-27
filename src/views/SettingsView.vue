<script setup lang="ts">
/** @file 桌面应用设置。系统启动项以 Windows 为准，语言和外观沿用当前用户的偏好。 */
import { ArrowLeft, ChevronRight, Languages, MonitorCog, Power, ScrollText } from "@lucide/vue";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { useAsyncState, useEventListener } from "@vueuse/core";
import { RadioGroupItem, RadioGroupRoot } from "reka-ui";
import { useI18n } from "vue-i18n";
import { useRouter } from "vue-router";
import SelectionPill from "@/components/common/SelectionPill.vue";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import type { Locale } from "@/i18n";
import { desktop } from "@/lib/desktop";
import { usePreferencesStore } from "@/stores/preferences";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 设置页与标题栏、托盘共用语言和主题。 */
const preferences = usePreferencesStore();
/** 应用日志在当前页打开，关闭后保留浏览位置。 */
const panels = useSitePanelsStore();
/** 设置项随选择即时翻译，语言名称始终使用原文。 */
const { t } = useI18n();
/** 已注册的界面语言。 */
const languages = { "zh-CN": "简体中文", en: "English" } satisfies Record<Locale, string>;
/** 返回来源页面时保留路径与查询参数。 */
const router = useRouter();
/** 浏览器预览不读写系统启动项。 */
const windows = desktop && import.meta.env.WINDOWS;

/** 传入目标值时修改启动项，首次进入或重新聚焦时只读取实际状态。 */
const { state: autostart, isLoading, error, executeImmediate: syncStartup } = useAsyncState(
  async (enabled?: boolean) => {
    if (enabled !== undefined) await (enabled ? enable() : disable());
    return isEnabled();
  },
  false, { immediate: windows, resetOnExecute: false },
);

if (windows) {
  useEventListener(window, "focus", () => {
    if (!isLoading.value) void syncStartup();
  });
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
        <div class="setting-row">
          <Power />
          <div>
            <label for="autostart">{{ t("settings.autoStart") }}</label>
            <p id="startup-hint">{{ t(windows ? "settings.autoStartHint" : "settings.windowsOnly") }}</p>
            <p v-if="error" role="alert">{{ t("settings.startupError") }}</p>
          </div>
          <Button v-if="error" variant="outline" @click="syncStartup()">{{ t("sites.retry") }}</Button>
          <Switch
            v-else id="autostart" :model-value="autostart" :disabled="!windows"
            :aria-busy="isLoading" aria-describedby="startup-hint"
            @update:model-value="!isLoading && syncStartup($event)"
          />
        </div>
      </div>
    </section>

    <section>
      <h2>{{ t("settings.appearance") }}</h2>
      <div class="surface">
        <div class="setting-row">
          <Languages />
          <span id="language-label">{{ t("app.language") }}</span>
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
        </div>
        <div class="setting-row">
          <MonitorCog />
          <div>
            <label for="system-theme">{{ t("app.follow") }}</label>
            <p id="theme-hint">{{ t("settings.followHint") }}</p>
          </div>
          <Switch
            id="system-theme" :model-value="preferences.selectedTheme === null" aria-describedby="theme-hint"
            @update:model-value="follow => preferences.setTheme(follow ? null : preferences.theme)"
          />
        </div>
      </div>
    </section>

    <section v-if="desktop">
      <h2>{{ t("settings.diagnostics") }}</h2>
      <div class="surface">
        <div class="setting-row">
          <ScrollText />
          <span>{{ t("logs.app") }}</span>
          <Button variant="ghost" @click="panels.utility = 'diagnostics'">
            {{ t("logs.view") }} <ChevronRight data-icon="inline-end" />
          </Button>
        </div>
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
.setting-row {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: center;
  gap: 12px;
  padding: 16px 0;
  font-weight: 530;
}
.setting-row + .setting-row { border-top: 1px solid var(--border); }
.setting-row > svg { width: 1.3rem; height: 1.3rem; color: var(--highlight); }
.setting-row p { font-size: .88rem; font-weight: 400; color: var(--muted-foreground); margin-top: 4px; }
.setting-row p[role="alert"] { color: var(--destructive); }
.setting-row:has([role="switch"]:enabled) label { cursor: pointer; }
@media (max-width: 700px), (max-height: 580px) {
  .settings-page { gap: 16px; padding-bottom: 12px; }
  .setting-row { padding-block: 12px; }
  .surface { padding-inline: 16px; }
}
@media (max-height: 500px) {
  .setting-row { padding-block: 8px; }
}
</style>
