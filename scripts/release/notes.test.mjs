import { expect, it } from "vitest";
import { releaseNotes } from "./notes.mjs";

it("从同一版本生成双语发布正文和两份独立的 Markdown 更新说明", () => {
  const notes = "- **Launch** a site.\n\n> Restart once.";
  const notesZh = "- **启动**网站。\n\n> 重启一次。";
  const body = `### English\n\n${notes}\n\n### 简体中文\n\n${notesZh}`;
  const changelog = `## 1.1.0\n\nNewer\n\n## 1.0.0\n\n${body}\n\n## 0.9.0\n\nOlder`;
  expect(releaseNotes(changelog.replaceAll("\n", "\r\n"), "1.0.0")).toEqual({ body, notes, notesZh });
});

it("发布前指出缺少翻译的版本，避免把下一版的内容当作译文", () => {
  const changelog = "## 1.1.0\n\n### English\n\nOnly English\n\n## 1.0.0\n\n### 简体中文\n\n旧版";
  expect(() => releaseNotes(changelog, "1.1.0")).toThrow("## 1.1.0");
});
