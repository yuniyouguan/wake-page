import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { useAsyncState, usePreferredDark } from "@vueuse/core";
import { defineStore } from "pinia";
import { computed, ref } from "vue";
import type { Locale } from "@/i18n";
import { desktop } from "@/lib/desktop";

/** 本机保存用户语言偏好的键名。 */
const localeKey = "wakepage.locale";

/** 只有用户明确选择外观时才保存主题，缺省时跟随系统。 */
const themeKey = "wakepage.theme";

/** 窗口可使用的两种配色。 */
export type Theme = "light" | "dark";

/** 读取手动主题，未选择时由系统决定当前配色。 */
function initialTheme(): Theme | null {
  const saved = localStorage.getItem(themeKey);
  return saved === "light" || saved === "dark" ? saved : null;
}

/** 优先恢复手动选择，首次启动时匹配系统语言，其他语言使用简体中文。 */
function initialLocale(): Locale {
  const saved = localStorage.getItem(localeKey);
  if (saved === "zh-CN" || saved === "en") return saved;
  return navigator.language.split("-")[0] === "en" ? "en" : "zh-CN";
}

/** 统一管理当前设备上的应用偏好。 */
export const usePreferencesStore = defineStore("preferences", () => {
  /** 当前界面使用的语言。 */
  const locale = ref(initialLocale());
  /** 用户明确指定的主题，空值代表自动。 */
  const selectedTheme = ref(initialTheme());
  /** 自动模式下跟随浏览器或 WebView 报告的系统外观。 */
  const systemDark = usePreferredDark();
  /** 页面和标题栏显示相同的实际主题。 */
  const theme = computed<Theme>(() => selectedTheme.value ?? (systemDark.value ? "dark" : "light"));
  /** 只有 Windows 桌面端提供登录启动项。 */
  const supportsStartup = desktop && import.meta.env.WINDOWS;
  /** 系统启动项是唯一数据源，写入后再读取生效值，失败保留上次结果。 */
  const { state: autostart, isLoading: syncingStartup, error: startupError, executeImmediate: readStartup } = useAsyncState(
    async (enabled?: boolean) => {
      if (enabled !== undefined) await (enabled ? enable() : disable());
      return isEnabled();
    },
    false, { immediate: false, resetOnExecute: false },
  );

  /** 聚焦和手动重试只读取，不在系统仍写入时发起第二次请求。 */
  function syncStartup(enabled?: boolean) {
    if (supportsStartup && !syncingStartup.value) return readStartup(enabled);
  }

  /** 切换界面语言并保留选择，供下次启动时使用。 */
  function setLocale(value: Locale) {
    locale.value = value;
    localStorage.setItem(localeKey, value);
  }

  /** 切换外观，也可以清除手动选择并重新跟随系统。 */
  function setTheme(value: Theme | null) {
    selectedTheme.value = value;
    if (value === null) localStorage.removeItem(themeKey);
    else localStorage.setItem(themeKey, value);
  }

  return {
    locale, selectedTheme, theme, setLocale, setTheme,
    supportsStartup, autostart, syncingStartup, startupError, syncStartup,
  };
});
