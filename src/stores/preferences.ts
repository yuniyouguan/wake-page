import { defineStore } from "pinia";
import type { Locale } from "@/i18n";

/** 本机保存用户语言偏好的键名。 */
const localeKey = "wakepage.locale";

/** 只有用户明确选择外观时才保存主题，缺省时跟随系统。 */
const themeKey = "wakepage.theme";

/** 窗口可使用的两种配色。 */
export type Theme = "light" | "dark";

/** 浏览器和 WebView 都通过此媒体查询报告系统外观。 */
export const systemTheme = window.matchMedia("(prefers-color-scheme: dark)");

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
export const usePreferencesStore = defineStore("preferences", {
  state: () => ({
    /** 当前界面使用的语言。 */
    locale: initialLocale(),
    /** 用户明确指定的主题，空值代表自动。 */
    selectedTheme: initialTheme(),
    /** 系统当前是否使用深色。 */
    systemDark: systemTheme.matches,
  }),
  getters: {
    /** 展示给页面和标题栏的实际主题。 */
    theme(state): Theme {
      return state.selectedTheme ?? (state.systemDark ? "dark" : "light");
    },
  },
  actions: {
    /** 切换界面语言并保留选择，供下次启动时使用。 */
    setLocale(locale: Locale) {
      this.locale = locale;
      localStorage.setItem(localeKey, locale);
    },
    /** 切换外观，也可以清除手动选择并重新跟随系统。 */
    setTheme(theme: Theme | null) {
      this.selectedTheme = theme;
      if (theme) localStorage.setItem(themeKey, theme);
      else localStorage.removeItem(themeKey);
    },
  },
});
