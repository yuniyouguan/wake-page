# 发布 Windows x64 版本

GitHub Actions 构建并签名一次。GitHub 和 Gitee 共用同一个 NSIS 安装包和同一份双语发布正文 `notes.md`。各自的 `latest.json` 只有安装包下载地址不同。

## 双语更新说明

在 [CHANGELOG.md](../CHANGELOG.md) 顶部添加版本段落，版本号不带 `v`。两个语言标题固定，英文在前。正文可以使用 Markdown 列表、强调、引用和代码。

```markdown
## 0.1.2

### English

- **Adaptive row height.** Making the window taller no longer hides a row.

### 简体中文

- **列表行高自适应**　拉高窗口时不再少显示一行。
```

`scripts/release/prepare.mjs` 提取对应版本。两个发布页展示完整的双语正文。清单的标准字段 `notes` 保存英文，扩展字段 `notes_zh` 保存简体中文，两者均为不含语言标题的 Markdown 字符串。更新弹窗按当前界面语言展示其中一份，缺少中文译文时使用 `notes`。

0.1.1 和 0.1.2 的客户端只读取 `notes`，因此升级到使用新格式的版本时会看到英文。已发布的旧清单仍保留原有中文。修改发布页正文不会改变附件或客户端已读取的说明。

## 签名与权限

- 本机保留 `.signing/updater.key` 和配套公钥。私钥没有口令，整个目录由 Git 忽略。请单独备份私钥，换电脑时需要自行恢复。GitHub Actions Secrets 不能读回原文。
- 在 GitHub 仓库的 Settings → Secrets and variables → Actions 中配置 `TAURI_SIGNING_PRIVATE_KEY`（私钥文件内容）和 `GITEE_TOKEN`（只授权镜像仓库的项目写权限）。仅签名步骤接收私钥，仅 Gitee 发布步骤接收令牌。GitHub 发布任务使用工作流自己的 `GITHUB_TOKEN`。
- `src-tauri/tauri.conf.json` 保存验证用的公钥。后续版本应沿用对应私钥。直接替换密钥会导致已经安装的客户端无法验证更新。

## 发布流程

1. 同步修改 `package.json`、`src-tauri/tauri.conf.json` 和 `src-tauri/Cargo.toml` 的版本，更新 `src-tauri/Cargo.lock` 中的本项目版本，按上方格式填写双语更新说明。
2. 在仓库根目录运行 `pnpm check`，确认后提交。将目标提交推到 GitHub 的 `release` 分支，确保镜像能同步该分支和标签。
3. 在该分支最新提交上创建并推送新的 `v<版本号>` 标签。只推分支不会发布。Git 的标签指向提交，工作流会在构建前比较标签提交和远端 `release` 分支的最新提交。
4. 在 [GitHub Actions](https://github.com/yuniyouguan/wake-page/actions/workflows/release.yml) 查看构建、签名验证和两边的发布结果。Gitee 任务会等待镜像标签并核对提交。同步延迟超过两分钟时，先确认镜像已同步，再单独重跑失败的任务。已有同名附件会先校验，缺少的附件按安装包、清单的顺序补齐。

[工作流](../.github/workflows/release.yml) 限定在原 GitHub 仓库运行。Gitee 只需接收镜像及 Release，无需再配置构建任务。

## 本地试包

Windows x64 上运行 `pnpm build:release`，产物位于 `release/<版本号>/github/` 和 `release/<版本号>/gitee/`。同级 `notes.md` 可用于预览正文。此命令只生成本地文件。

```powershell
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib verifies_signed_release -- --ignored
```

该测试用内置公钥验证两份产物，另外检查篡改安装包或清单版本都会被拒绝。测试不会启动安装器。

## 发布后核对

确认两个发布页正文均与 `notes.md` 一致。分别访问 [GitHub 清单](https://github.com/yuniyouguan/wake-page/releases/latest/download/latest.json) 和 [Gitee 清单](https://gitee.com/yuniyouguan/wake-page/releases/download/latest/latest.json)。确认版本、`notes`、`notes_zh`、时间和签名一致，`platforms.windows-x86_64.url` 指向各自仓库的版本附件，匿名下载两份安装包的 SHA-256 一致。

双源并发检查以首个有效结果为准，包括“已是最新版本”。镜像尚未同步时可能先收到上一版，待两边均发布后可点击更新图标重新检查。
