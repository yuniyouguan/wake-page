import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { run } from "@tauri-apps/cli";

const { version } = JSON.parse(await readFile("package.json", "utf8"));
const config = JSON.parse(await readFile("src-tauri/tauri.conf.json", "utf8"));
const tag = `v${version}`;
if (config.version !== version || (process.env.GITHUB_REF_NAME && process.env.GITHUB_REF_NAME !== tag)) {
  throw new Error("标签、package.json 和 tauri.conf.json 的版本必须一致");
}

const changes = (await readFile("CHANGELOG.md", "utf8")).replaceAll("\r\n", "\n");
const section = changes.split(/^## /m).find(part => part.startsWith(version + "\n"));
const notes = section?.slice(version.length).trim();
if (!notes) throw new Error(`CHANGELOG.md 缺少 ## ${version} 的更新内容`);

// 用 Tauri 给同一个 NSIS 安装包签一次名，私钥只在签名步骤可用。
const filename = `${config.productName}_${version}_x64-setup.exe`;
const installer = join("src-tauri/target/release/bundle/nsis", filename);
if (!process.env.TAURI_SIGNING_PRIVATE_KEY) {
  process.env.TAURI_SIGNING_PRIVATE_KEY_PATH = ".signing/updater.key";
}
await run(["signer", "sign", "--app-version", version, "--password", "", installer], "tauri");
const signature = (await readFile(installer + ".sig", "utf8")).trim();

const root = join("release", version);
const metadata = { version, notes, pub_date: new Date().toISOString() };
for (const endpoint of config.plugins.updater.endpoints) {
  const repo = new URL(endpoint.split("/releases/")[0]);
  const url = `${repo}/releases/download/${tag}/${filename}`;
  const manifest = { ...metadata, platforms: { "windows-x86_64": { url, signature } } };
  const dir = join(root, repo.hostname.split(".")[0]);
  await mkdir(dir, { recursive: true });
  await copyFile(installer, join(dir, filename));
  await writeFile(join(dir, basename(endpoint)), JSON.stringify(manifest, null, 2) + "\n");
}
await writeFile(join(root, "notes.md"), notes + "\n");
console.log(`已生成 ${root} 的 GitHub 和 Gitee 更新包`);
