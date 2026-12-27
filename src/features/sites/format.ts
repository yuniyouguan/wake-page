import type { SiteConfig } from "@/features/sites/types";

/** 即使网站已停止也能按保留端口搜索。 */
export function siteAddress(site: SiteConfig) {
  return `localhost:${site.port}`;
}

/** 显示原始授权对象，单文件编辑时不能丢失文件名。 */
export function sitePath(site: SiteConfig) {
  if (site.scope === "directory") return site.folder;
  const separator = site.folder.includes("\\") ? "\\" : "/";
  return site.folder.replace(/[\\/]$/, "") + separator + site.entry;
}
