/** @file 用真实 Pinia 实例验证两个页面和托盘共用的网站操作。 */
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, expect, it } from "vitest";
import { siteName } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import type { Site, SiteSettingsDraft } from "@/features/sites/types";
import { useSitePanelsStore } from "@/stores/sitePanels";

beforeEach(() => {
  setActivePinia(createPinia());
});

/** 与配置表单相同，只提交可编辑字段，不把测试中的运行状态写回网站。 */
function settings(site: Site, port: number): SiteSettingsDraft {
  const { folder, category, type, command, openMode } = site;
  return { name: siteName(site), folder, category, type, command, openMode, port };
}

it("同 ID 的新快照保留收藏顺序，取消、重新收藏和移除都作用于最新记录", () => {
  const sites = useSitesStore();
  const [first, second] = sites.favorites;
  sites.moveFavorite(0, 1);
  sites.items = sites.items.map(site => ({ ...site }));

  expect(sites.favorites[0].id).toBe(second.id);
  expect(sites.favorites[1]).toBe(sites.byId.get(first.id));
  expect(sites.favorites[1]).not.toBe(first);
  expect(sites.isFavorite(first.id)).toBe(true);
  sites.toggleFavorite(first.id);
  expect(sites.isFavorite(first.id)).toBe(false);
  sites.toggleFavorite(first.id);
  expect(sites.favoriteIds.filter(id => id === first.id)).toHaveLength(1);
  sites.remove(first.id);
  expect(sites.favoriteIds).not.toContain(first.id);
  expect(sites.byId.has(first.id)).toBe(false);
});

it("端口冲突不改变最近使用顺序，保存空闲端口后可重试并保留上次日志", () => {
  const sites = useSitesStore();
  const busy = sites.running[0].port;
  sites.add("冲突测试", "test");
  const site = sites.items[0];
  const originalPort = site.port;
  sites.add("后添加的网站", "other");
  sites.updateSettings(site.id, settings(site, busy));
  sites.start(site.id);
  expect(site.failedPort).toBe(busy);
  expect(site.startedAt).toBeUndefined();
  expect(sites.items[0].id).not.toBe(site.id);

  sites.updateSettings(site.id, settings(site, originalPort));
  expect(site.failedPort).toBeUndefined();
  sites.start(site.id);
  expect(sites.running[0]).toBe(site);
  expect(site.logs.map(log => log.event)).toEqual(["start", "busy", "start", "ready"]);
});

it("仅预览不启动，搜索打开后再次打开不重启网站", () => {
  const sites = useSitesStore();
  const panels = useSitePanelsStore();
  sites.add("新网站", "sample");
  const site = sites.items[0];
  panels.preview(site.id);
  expect(site.startedAt).toBeUndefined();
  panels.dialog = null;
  panels.showDialog("search");
  panels.open(sites.search("新网站")[0].id);
  expect(panels.dialog).toEqual({ siteId: site.id });
  expect(sites.running).toContain(site);
  const startedAt = site.startedAt;
  panels.dialog = null;
  panels.open(site.id);
  expect(site.startedAt).toBe(startedAt);
  expect(site.logs.map(log => log.event)).toEqual(["start", "ready"]);
});

it("托盘和快捷键不能覆盖已打开的表单或详情抽屉", () => {
  const panels = useSitePanelsStore();
  panels.showDialog("add");
  panels.showDialog("search");
  expect(panels.dialog).toBe("add");
  panels.dialog = null;
  panels.details(undefined, "traffic", "views");
  panels.showDialog("search");
  expect(panels.dialog).toBeNull();
  expect(panels.drawer?.metric).toBe("views");
  panels.drawer = null;
  panels.showDialog("search");
  expect(panels.dialog).toBe("search");
});
