import { defineStore } from "pinia";
import type { Locale } from "@/i18n";

/** 本机保存用户语言偏好的键名。 */
const localeKey = "wakepage.locale";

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
  }),
  actions: {
    /** 切换界面语言并保留选择，供下次启动时使用。 */
    setLocale(locale: Locale) {
      this.locale = locale;
      localStorage.setItem(localeKey, locale);
    },
  },
});
