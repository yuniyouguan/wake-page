import MarkdownIt from "markdown-it";

// 清单里的文字只用来排版，不允许执行 HTML、打开链接或加载外部资源。
const markdown = new MarkdownIt({ html: false });
markdown.renderer.rules.link_open = markdown.renderer.rules.link_close = () => "";
markdown.renderer.rules.image = (tokens, i) => markdown.utils.escapeHtml(tokens[i].content);

export function renderNotes(notes: string) {
  return markdown.render(notes);
}
