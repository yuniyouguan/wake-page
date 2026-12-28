import type { SiteConfig } from "@/features/sites/types";

/** 网站库与详情抽屉共用同一组类型名称。 */
export const siteTypeLabels: Record<SiteConfig["service"]["driver"], string> = { static: "HTML" };

/** 即使网站已停止也能按保留端口搜索。 */
export function siteAddress(site: SiteConfig, liveUrl?: string | null) {
  if (liveUrl) return new URL(liveUrl).host;
  return `localhost:${site.service.port}`;
}

/** 显示原始授权对象，单文件编辑时不能丢失文件名。 */
export function sitePath(site: SiteConfig) {
  if (site.service.scope === "directory") return site.folder;
  const separator = site.folder.includes("\\") ? "\\" : "/";
  return site.folder.replace(/[\\/]$/, "") + separator + site.entry;
}
