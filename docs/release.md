# 发布 Windows x64 版本

GitHub Actions 构建并签名一次。GitHub 和 Gitee 各发布同一个 NSIS 安装包和一份 `latest.json`。两份清单只有安装包的下载地址不同。应用内更新、两个 Release 的正文均取自 [CHANGELOG.md](../CHANGELOG.md) 的对应版本段落。

## 签名与权限

- 本机保留 `.signing/updater.key` 和配套公钥。私钥没有口令，整个目录由 Git 忽略。请单独备份私钥，换电脑时需要自行恢复。GitHub Actions Secrets 不能读回原文。
- 在 GitHub 仓库的 Settings → Secrets and variables → Actions 中配置 `TAURI_SIGNING_PRIVATE_KEY`（私钥文件内容）和 `GITEE_TOKEN`（只授权镜像仓库的项目写权限）。仅签名步骤接收私钥，仅 Gitee 发布步骤接收令牌。GitHub 发布任务使用工作流自己的 `GITHUB_TOKEN`。
- `src-tauri/tauri.conf.json` 保存验证用的公钥。后续版本应沿用对应私钥。直接替换密钥会导致已经安装的客户端无法验证更新。

## 发布流程

1. 同步修改 `package.json`、`src-tauri/tauri.conf.json` 和 `src-tauri/Cargo.toml` 的版本，更新 `src-tauri/Cargo.lock` 中的本项目版本。在 `CHANGELOG.md` 顶部添加形如 `## 0.1.1` 的段落，标题不带 `v`。正文支持 Markdown 列表、强调、引用和代码。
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

分别访问 [GitHub 清单](https://github.com/yuniyouguan/wake-page/releases/latest/download/latest.json) 和 [Gitee 清单](https://gitee.com/yuniyouguan/wake-page/releases/download/latest/latest.json)。确认版本、说明、时间和签名一致，`platforms.windows-x86_64.url` 指向各自仓库的版本附件，匿名下载两份安装包的 SHA-256 一致。

双源并发检查以首个有效结果为准，包括“已是最新版本”。镜像尚未同步时可能先收到上一版，待两边均发布后可点击更新图标重新检查。
