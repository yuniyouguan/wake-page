import type { Site } from "@/features/sites/types";
import { i18n } from "@/i18n";

/** 切换语言时仅翻译示例名称，保留用户输入的原文。 */
export function siteName(site: Site): string {
  return site.name ?? i18n.global.t(`samples.${site.id}`);
}

/** 列表展示、搜索和复制链接时使用同一地址。 */
export function siteAddress(site: Site) {
  return `localhost:${site.port}`;
}
