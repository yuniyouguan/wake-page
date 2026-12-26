import { createI18n } from "vue-i18n";
import en from "@/i18n/locales/en";
import zhCN from "@/i18n/locales/zh-CN";

/** 界面语言和对应的本地翻译资源。 */
const messages = { "zh-CN": zhCN, en };

/** 从翻译资源推导可用的语言标识。 */
export type Locale = keyof typeof messages;

/** 全局翻译实例，缺失的文案回退到简体中文。 */
export const i18n = createI18n({
  legacy: false,
  locale: "zh-CN",
  fallbackLocale: "zh-CN",
  messages,
});
