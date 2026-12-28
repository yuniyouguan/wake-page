import type { Channel } from "@tauri-apps/api/core";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { createPinia, disposePinia, getActivePinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { useUpdatesStore } from "@/features/updates/store";

vi.mock("@/lib/desktop", () => ({ desktop: true }));

const release = { version: "0.1.2", notes: "更新说明" };
beforeEach(() => {
  setActivePinia(createPinia());
  vi.stubGlobal("window", { crypto });
  vi.stubGlobal("localStorage", { getItem: () => null, setItem: vi.fn() });
});

afterEach(() => {
  disposePinia(getActivePinia()!);
  clearMocks();
  vi.unstubAllGlobals();
});

it.runIf(import.meta.env.WINDOWS)("并发检查只发一次，手动检查失败保留原版本，下次成功后清除提示", async () => {
  const ipc = vi.fn().mockResolvedValueOnce(release).mockRejectedValueOnce("check").mockResolvedValue(null);
  mockIPC(ipc);
  const updates = useUpdatesStore();
  await Promise.all([updates.check(), updates.check()]);
  expect(ipc).toHaveBeenCalledTimes(1);
  expect(updates.available).toEqual(release);
  updates.setAutomatic(false);
  await updates.check();
  expect(updates.error).toBe("check");
  expect(updates.available).toEqual(release);
  await updates.install();
  expect(ipc).toHaveBeenCalledTimes(2);
  await updates.check();
  expect(updates.available).toBeNull();
  expect(updates.error).toBe("");
  expect(ipc).toHaveBeenCalledTimes(3);
});

it.runIf(import.meta.env.WINDOWS)("下载期间显示进度且不可重复安装，验签失败后保留重查入口", async () => {
  const calls: string[] = [];
  mockIPC((command, payload) => {
    calls.push(command);
    if (command === "check_update") return release;
    const { progress, version } = payload as { progress: Channel<unknown>; version: string };
    expect(version).toBe(release.version);
    progress.onmessage({ phase: "downloading", downloaded: 25, total: 50 });
    return Promise.reject("verification");
  });
  const updates = useUpdatesStore();
  await updates.check();
  const installing = updates.install();
  expect(updates.progress).toMatchObject({ downloaded: 25, total: 50 });
  await Promise.all([installing, updates.install(), updates.check()]);
  expect(calls).toEqual(["check_update", "install_update"]);
  expect(updates.error).toBe("verification");
  expect(updates.progress).toBeUndefined();
  expect(updates.available).toEqual(release);
  expect(updates.canInstall).toBe(false);
  await updates.install();
  expect(calls).toEqual(["check_update", "install_update"]);
  await updates.check();
  expect(updates.canInstall).toBe(true);
});
