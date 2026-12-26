import type zhCN from "@/i18n/locales/zh-CN";

/** 英文文案，编译时检查翻译键是否与简体中文一致。 */
export default {
  app: {
    name: "WakePage",
    description: "Local web app launcher",
    switchLanguage: "Switch to Simplified Chinese",
    otherLanguage: "简体中文",
  },
} satisfies typeof zhCN;
