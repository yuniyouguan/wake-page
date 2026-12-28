// 两个发布页共用整个版本段落，客户端只展示当前语言的正文。
export function releaseNotes(changelog, version) {
  const section = changelog.replaceAll("\r\n", "\n").split(/^## /m)
    .find(part => part.startsWith(version + "\n"));
  const body = section?.slice(version.length).trim();
  const parts = body?.match(/^### English\n(.*?)\n### 简体中文\n(.*)$/s);
  const notes = parts?.[1].trim();
  const notesZh = parts?.[2].trim();
  if (!notes || !notesZh) {
    throw new Error(`CHANGELOG.md 的 ## ${version} 需要依次包含 ### English 和 ### 简体中文 的更新内容`);
  }
  return { body, notes, notesZh };
}
