/** @file 以 Tauri 的测试接口替代系统写入，不更改用户的登录启动项和 Skill 文件。 */
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { useSkillStore } from "@/features/skill/store";
import { usePreferencesStore } from "@/stores/preferences";

vi.mock("@/lib/desktop", () => ({ desktop: true }));

beforeEach(() => {
  setActivePinia(createPinia());
  vi.stubGlobal("window", {});
  vi.stubGlobal("localStorage", { getItem: () => null, setItem: vi.fn() });
});

afterEach(() => {
  clearMocks();
  vi.unstubAllGlobals();
});

it.runIf(import.meta.env.WINDOWS)("开机自启以系统读回结果为准，写入失败后可重试", async () => {
  const ipc = vi.fn().mockResolvedValueOnce(undefined).mockResolvedValueOnce(true)
    .mockRejectedValueOnce("拒绝修改").mockResolvedValueOnce(false);
  mockIPC(ipc);
  const preferences = usePreferencesStore();
  await Promise.all([preferences.syncStartup(true), preferences.syncStartup()]);
  expect(preferences.autostart).toBe(true);
  await preferences.syncStartup(false);
  expect(preferences.startupError).toBeTruthy();
  expect(preferences.autostart).toBe(true);
  await preferences.syncStartup();
  expect(preferences.autostart).toBe(false);
  expect(preferences.startupError).toBeUndefined();
  expect(ipc.mock.calls.map(([command]) => command)).toEqual([
    "plugin:autostart|enable", "plugin:autostart|is_enabled",
    "plugin:autostart|disable", "plugin:autostart|is_enabled",
  ]);
});

it("Skill 已写入但 MCP 端口占用时保留安装结果，迟到的版本查询不再打开首次引导", async () => {
  let finish!: (status: string) => void;
  const check = new Promise(resolve => { finish = resolve; });
  mockIPC(command => command === "skill_status" ? check : { status: "installed", mcpError: "PORT_IN_USE" });
  const skill = useSkillStore();
  const guide = skill.check();
  await skill.install();
  finish("missing");
  expect(await guide).toBe(false);
  expect(skill.installed).toBe(true);
  expect(skill.issue).toBe("PORT_IN_USE");
});
