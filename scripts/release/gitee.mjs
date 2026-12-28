import { readFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const { GITEE_TOKEN, GITHUB_REF_NAME: tag, GITHUB_REPOSITORY, RELEASE_COMMIT, RELEASE_TITLE } = process.env;
if (!GITEE_TOKEN) throw new Error("缺少 GITEE_TOKEN");
const repo = `https://gitee.com/api/v5/repos/${GITHUB_REPOSITORY}`;
const dir = join("release", tag.slice(1), "gitee");
const manifest = JSON.parse(await readFile(join(dir, "latest.json"), "utf8"));
const { url } = manifest.platforms["windows-x86_64"];

async function api(path, body) {
  const response = await fetch(repo + path, {
    method: body ? "POST" : "GET",
    headers: { Authorization: `token ${GITEE_TOKEN}` },
    body,
  });
  if (!response.ok) throw new Error(`Gitee ${path} HTTP ${response.status}`);
  return body instanceof FormData ? response.text() : response.json();
}

// 镜像同步可能晚于标签推送。先核对提交，避免在 Gitee 默认分支创建同名错误标签。
for (let attempt = 0; ; attempt++) {
  const tags = await api("/tags?per_page=100");
  const mirror = tags.find(item => item.name === tag);
  if (mirror) {
    if (mirror.commit.sha !== RELEASE_COMMIT) throw new Error(`Gitee ${tag} 指向不同的提交`);
    break;
  }
  if (attempt === 12) throw new Error(`Gitee 尚未同步 ${tag}，同步后可单独重跑此任务`);
  await delay(10_000);
}

const release = await api(`/releases/tags/${tag}`) ?? await api("/releases", new URLSearchParams({
  tag_name: tag,
  target_commitish: RELEASE_COMMIT,
  name: RELEASE_TITLE,
  body: await readFile(join(dir, "..", "notes.md"), "utf8"),
  prerelease: "false",
}));

// 安装包先上传，清单最后可用。失败重跑只补缺失的附件，保留已发布的内容。
for (const name of [basename(url), "latest.json"]) {
  const bytes = await readFile(join(dir, name));
  if (!release.assets?.some(asset => asset.name === name)) {
    const form = new FormData();
    form.set("file", new Blob([bytes]), name);
    await api(`/releases/${release.id}/attach_files`, form);
  }
  const download = await fetch(new URL(name, url));
  if (!download.ok || !bytes.equals(Buffer.from(await download.arrayBuffer()))) {
    throw new Error(`Gitee ${name} 公开下载校验失败`);
  }
  console.log(`已验证 ${name}`);
}
