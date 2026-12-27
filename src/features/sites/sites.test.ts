/** @file 验证原生快照与界面状态的衔接。真实数据库、HTTP 与 MCP 在 Rust 侧集成测试。 */
import { invoke } from "@tauri-apps/api/core";
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, expect, it, vi } from "vitest";
import { useRuntimeStore } from "@/features/runtime/store";
import { sitePath } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import type { Site, Snapshot } from "@/features/sites/types";
import { trafficTotals } from "@/features/statistics/metrics";
import { useSitePanelsStore } from "@/stores/sitePanels";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

/** 独立替换 IPC 边界，测试不会加载开发时的预设网站。 */
const call = vi.mocked(invoke);

beforeEach(() => {
  setActivePinia(createPinia());
  call.mockReset();
});

/** 仅用于测试独立快照和用户输入，覆盖单文件授权。 */
function record(id: string, order: number | null = null): Site {
  return {
    id, name: "站点" + id, folder: "D:\\临时目录", entry: "index.html", scope: "file",
    driver: "static", category: "other", port: 5200, openMode: "browser", favoriteOrder: order,
    lastUsed: null, createdAt: 1, status: "stopped", runId: null, startedAt: null,
    url: null, error: null, cover: null, capturing: false, coverFailed: false,
  };
}

it("新库为空，单文件检测后仍按文件导入，重复登记沿用已保存名称", async () => {
  const sites = useSitesStore();
  expect(sites.items).toEqual([]);
  const site = record("甲");
  call.mockResolvedValueOnce({ created: false, site }).mockResolvedValueOnce({ sites: [site], categories: [] });
  const input = { name: "新名称", path: sitePath(site), category: "other" };
  const saved = await sites.add(input);
  expect(input.path).toBe("D:\\临时目录\\index.html");
  expect(call).toHaveBeenCalledWith("import_site", { input });
  expect(saved).toMatchObject({ created: false, site: { name: site.name } });
  expect(sites.search("甲")).toEqual(sites.search("5200"));
  expect(sites.recent).toHaveLength(0);
});

it("收藏按可见顺序提交，重读新快照后沿用同一网站 ID，写入失败时回滚", async () => {
  const sites = useSitesStore();
  const snapshot = { sites: [record("a", 0), record("b", 1)], categories: [] };
  call.mockResolvedValueOnce(snapshot);
  await sites.reload();
  const reversed = { sites: [record("a", 1), record("b", 0)], categories: [] };
  call.mockResolvedValueOnce(undefined).mockResolvedValueOnce(reversed);
  await sites.moveFavorite(0, 1);
  expect(call).toHaveBeenCalledWith("save_favorites", { ids: ["b", "a"] });
  expect(sites.favorites[0]).toBe(sites.byId.get("b"));
  call.mockRejectedValueOnce({ code: "DATABASE_ERROR" }).mockResolvedValueOnce(reversed);
  await sites.toggleFavorite("b");
  expect(sites.favorites.map(site => site.id)).toEqual(["b", "a"]);
});

it("旧快照较晚返回也不会覆盖来自 MCP 的最新状态", async () => {
  const sites = useSitesStore();
  let finish!: (data: Snapshot) => void;
  call.mockReturnValueOnce(new Promise(resolve => { finish = resolve; }));
  const stale = sites.reload();
  const current = { ...record("a"), status: "running", lastUsed: 123 };
  call.mockResolvedValueOnce({ sites: [current], categories: [] });
  await sites.reload();
  finish({ sites: [], categories: [] });
  await stale;
  expect(sites.running).toEqual([current]);
  expect(sites.recent).toEqual([current]);
});

it("预览不启动，连续点击打开只提交一次，打开失败后仍按原生快照显示运行中", async () => {
  const panels = useSitePanelsStore();
  const runtime = useRuntimeStore();
  panels.preview("a");
  expect(call).not.toHaveBeenCalled();
  const site = { ...record("a"), status: "running" };
  call.mockRejectedValueOnce({ code: "OPEN_FAILED" });
  await Promise.all([runtime.control("a", "open"), runtime.control("a", "open")]);
  expect(call).toHaveBeenCalledTimes(1);
  expect(call).toHaveBeenCalledWith("control_site", { id: "a", action: "open" });
  // 收到就绪事件后读取的快照与浏览器操作结果相互独立。
  call.mockResolvedValueOnce({ sites: [site], categories: [] });
  await useSitesStore().reload();
  expect(useSitesStore().running[0].id).toBe("a");
  expect(useSitesStore().recent).toHaveLength(0);
});

it("全站、单站与跨日的指标独立聚合，无记录时只返回零", () => {
  const data = [
    { siteId: "a", daysAgo: 0, visitors: 1, views: 2 },
    { siteId: "b", daysAgo: 0, visitors: 1, views: 3 },
    { siteId: "a", daysAgo: 1, visitors: 2, views: 7 },
  ];
  expect(trafficTotals(data)).toEqual({ visitors: 2, views: 5 });
  expect(trafficTotals(data, 1, "a")).toEqual({ visitors: 2, views: 7 });
  expect(trafficTotals(data, 1, "b")).toEqual({ visitors: 0, views: 0 });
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
