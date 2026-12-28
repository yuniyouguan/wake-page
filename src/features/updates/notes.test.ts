import { expect, it } from "vitest";
import { renderNotes } from "@/features/updates/notes";

it("渲染 Markdown 排版，保留链接和图片说明，禁用远程资源和 HTML", () => {
  const html = renderNotes([
    "- **更新** [文档](https://example.org)",
    "- ![封面](https://example.org/cover.png)",
    "- <img src=x onerror=alert(1)>",
  ].join("\n"));
  expect(html).toContain("<li><strong>更新</strong> 文档</li>");
  expect(html).toContain("<li>封面</li>");
  expect(html).not.toMatch(/<img|<a |example\.org/);
});
