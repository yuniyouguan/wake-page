/** @file 使用 Tauri 的事件模拟验证真实 Store 之间的刷新和释放行为。 */
import { emit, listen } from "@tauri-apps/api/event";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { createPinia, disposePinia, setActivePinia, type Pinia } from "pinia";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { effectScope, type EffectScope } from "vue";
import { useLibrarySync } from "@/composables/useLibrarySync";
import { useLogsStore } from "@/features/logs/store";
import { useRuntimeStore } from "@/features/runtime/store";
import { useSitesStore } from "@/features/sites/store";
import { appWindow } from "@/lib/desktop";

vi.mock("@/lib/desktop", () => ({ desktop: true, appWindow: { listen: vi.fn(listen) } }));

/** 每个场景独立创建应用订阅和 Store，避免事件跨测试传播。 */
let scope: EffectScope;
/** 释放 Store 自身的侦听器。 */
let pinia: Pinia;
/** 不计入 Tauri 内部的订阅与取消订阅调用。 */
const ipc = vi.fn<(command: string) => unknown>();

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal("window", Object.assign(new EventTarget(), { crypto }));
  pinia = createPinia();
  setActivePinia(pinia);
  scope = effectScope();
  ipc.mockReset().mockImplementation(command => {
    if (command === "library_snapshot") return { sites: [], categories: [] };
    if (command === "daily_traffic" || command === "site_logs") return [];
  });
  mockIPC(ipc, { shouldMockEvents: true });
});

afterEach(async () => {
  scope.stop();
  disposePinia(pinia);
  await vi.advanceTimersByTimeAsync(0);
  clearMocks();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

/** 首屏只加载网站和统计，后续断言独立统计操作触发的读写。 */
async function mount() {
  scope.run(useLibrarySync);
  await vi.advanceTimersByTimeAsync(0);
  expect(commands()).toEqual(["library_snapshot", "daily_traffic"]);
  ipc.mockClear();
  return useSitesStore();
}

/** 保留命令执行顺序，忽略平台传递的参数细节。 */
function commands() {
  return ipc.mock.calls.map(([name]) => name);
}

it("写入前后到达的通知均只回读一次，连续移除事件也不会重复刷新", async () => {
  const sites = await mount();
  const input = { name: "测试", category: "other", path: "D:\\demo\\index.html" };
  ipc.mockResolvedValueOnce({ created: true, site: { id: "a" } });
  await sites.add(input);
  await emit("library-changed", "sites");
  await vi.advanceTimersByTimeAsync(150);
  ipc.mockImplementationOnce(() => emit("library-changed", "sites"));
  await sites.updateSettings({ id: "a", name: "新名称", category: "other" });
  await vi.advanceTimersByTimeAsync(150);
  await sites.toggleFavorite("a");
  await emit("library-changed", "sites");
  await vi.advanceTimersByTimeAsync(150);
  await sites.remove("a");
  await emit("library-changed", "sites");
  await emit("library-changed", "sites");
  await vi.advanceTimersByTimeAsync(150);
  expect(commands()).toEqual([
    "import_site", "library_snapshot", "update_site", "library_snapshot",
    "save_favorites", "library_snapshot", "remove_site", "library_snapshot",
  ]);
});

it("重复登记不刷新，分类保存和之后独立到达的 MCP 变更均能更新快照", async () => {
  const sites = await mount();
  ipc.mockResolvedValueOnce({ created: false, site: { id: "a" } });
  await sites.add({ name: "同名", category: "other", path: "D:\\demo\\index.html" });
  await sites.saveCategory({ name: "工具", color: "green", icon: "folder" });
  await emit("library-changed", "sites");
  await vi.advanceTimersByTimeAsync(150);
  ipc.mockResolvedValueOnce({ sites: [{ id: "external" }], categories: [] });
  await emit("library-changed", "sites");
  await vi.advanceTimersByTimeAsync(150);
  expect(sites.byId.has("external")).toBe(true);
  expect(commands()).toEqual(["import_site", "save_category", "library_snapshot", "library_snapshot"]);
});

it("只刷新正在查看的网站历史，清理只读一次，关闭后释放等待中的刷新", async () => {
  await mount();
  const logs = useLogsStore();
  const viewer = effectScope();
  const history = viewer.run(() => logs.siteHistory("a"))!;
  await history.clear();
  await emit("library-changed", "history");
  await vi.advanceTimersByTimeAsync(150);
  await emit("library-changed", "history");
  viewer.stop();
  await emit("library-changed", "history");
  await vi.advanceTimersByTimeAsync(150);
  expect(commands()).toEqual(["site_logs", "clear_site_history", "site_logs"]);
});

it("订阅失败时写入仍可同步，窗口重新聚焦后补齐网站和统计", async () => {
  vi.mocked(appWindow!.listen).mockRejectedValueOnce({ code: "DATABASE_ERROR" });
  const sites = await mount();
  await sites.removeCategory("old");
  window.dispatchEvent(new Event("focus"));
  await vi.advanceTimersByTimeAsync(150);
  expect(commands()).toEqual(["remove_category", "library_snapshot", "library_snapshot", "daily_traffic"]);
});

it.each([true, false])("停止后网站状态和已打开的日志各刷新一次，订阅可用为 %s", async listening => {
  if (!listening) vi.mocked(appWindow!.listen).mockRejectedValueOnce({ code: "DATABASE_ERROR" });
  await mount();
  scope.run(() => useLogsStore().siteHistory("a"));
  await useRuntimeStore().control("a", "stop");
  if (listening) {
    await emit("library-changed", "sites");
    await emit("library-changed", "history");
  }
  await vi.advanceTimersByTimeAsync(150);
  expect(commands()).toEqual(["site_logs", "control_site", "library_snapshot", "site_logs"]);
});

it("窗口在订阅完成前卸载时不会重新读取数据或遗留监听", async () => {
  scope.run(useLibrarySync);
  scope.stop();
  await vi.advanceTimersByTimeAsync(0);
  await emit("library-changed", "sites");
  window.dispatchEvent(new Event("focus"));
  await vi.advanceTimersByTimeAsync(150);
  expect(commands()).toEqual([]);
});
