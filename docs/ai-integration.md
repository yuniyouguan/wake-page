# 唤页的 MCP 与 Skill

> 阶段 A 已接入静态入口检测。当前只提供 `inspect_project`。导入、持久化、启动和快捷方式仍在规划中。

[上手](#setup) · [检测工具](#inspect) · [架构](#architecture) · [后续流程](#flow) · [工具规划](#commands) · [项目配置](#project) · [排错](#errors) · [验收](#milestones)

<a id="setup"></a>

## 1. 用自己的 index.html 试一次

**直接在桌面端检查**　打开「添加网站」，选择 `index.html`，或粘贴文件及其所在目录的绝对路径并点「检测网站」。检查通过后显示静态入口，名称留空时自动填写网页标题或目录名。此时没有添加记录。继续点「添加到预览」才更新当前会话的演示列表，刷新后还原。在已停止网站的「网站详情 → 配置」中点「重新识别」，可用同一套规则检查路径。识别只更新草稿，保存后才应用到本次预览。浏览器预览保留原演示表单。

**让 Agent 检查**　以下操作在安装了唤页的电脑上进行。

1. 启动唤页桌面版，MCP 自动在本机运行。首次启动且未安装时，标题栏会给出简短指引，按 `Esc` 或点击其他位置即可跳过。
2. 第一次使用时，点击标题栏的「安装全局 Skill」。已有旧版时，点击同一位置的「更新 Skill」。成功后按钮显示「Skill 已安装」，再次点击可查看重启提示和使用示例。
3. **请重启 AI 软件。** 保持唤页运行，完全退出并重新打开 AI 软件，让它加载安装或更新后的 Skill。在项目目录中新开一个对话，点击示例右侧的复制图标，粘贴并发送 `$wakepage 检查当前目录的静态网站`。首次接入时由 Agent 根据 [SKILL.md](../src-tauri/skills/wakepage/SKILL.md) 注册 MCP。按需重新加载客户端，用实际检测结果确认工具可用。
4. 在 Windows 上，点击关闭按钮或按 `Alt+F4` 只会将窗口收起到托盘，MCP 仍可用。左键单击托盘图标可唤回窗口。右键单击图标并选择「退出」才会停止监听。重新启动唤页后自动恢复，无需重装 Skill 或修改 Agent 配置。

Skill 安装在 `~/.agents/skills/wakepage/SKILL.md`，Windows 下对应 `%USERPROFILE%\.agents\skills\wakepage\SKILL.md`。唤页只写入这一个文件，不改动客户端配置。Codex 的用户级技能发现方式见 [Codex 技能目录](https://learn.chatgpt.com/docs/build-skills)。

### Skill 版本与更新

唤页启动时只读取本机文件，对照随应用分发的 [SKILL.md](../src-tauri/skills/wakepage/SKILL.md) 检查版本。检查和更新都在本机完成。

| 本机状态 | 标题栏操作 |
| --- | --- |
| 未安装 | 「安装全局 Skill」创建文件 |
| 没有可识别的版本号，或版本较低 | 「更新 Skill」用随包文件替换本机副本。旧文件的修改会被覆盖，不另存备份 |
| 同版或更新 | 「Skill 已安装」查看用法，不改写文件或降级 |
| 读取失败 | 「检查 Skill」重试。若仍无法读取，请检查文件权限 |

发布新版 Skill 时，在文件头的 `metadata.version` 中填写带引号的三段式语义版本号，例如 `"1.0.0"`。Skill 版本独立于唤页应用版本。更新 Skill 内容时递增版本号，只有应用代码变化时无需改动。正文差异和构建标记不触发更新。

### Agent 注册服务

优先使用客户端自身的 MCP 设置。服务名为 `wakepage`，传输方式为 **Streamable HTTP**，地址为 `http://127.0.0.1:17846/mcp`。已经配置相同地址时直接复用。遇到同名但不同地址的配置或已禁用的服务，保留原项并说明差异。Codex 的配置片段如下，其他客户端的 JSON 示例见随包 Skill。[Codex MCP 配置](https://learn.chatgpt.com/docs/extend/mcp?surface=cli)

```toml
[mcp_servers.wakepage]
url = "http://127.0.0.1:17846/mcp"
```

<a id="inspect"></a>

## 2. 当前的检测工具

`inspect_project` 接受一个参数 `path`。例如 `{"path":"D:\\Websites\\ledger"}` 与 `{"path":"D:\\Websites\\ledger\\index.html"}` 对同一个入口返回相同结果。它只看指定目录，不搜索子项目，不执行脚本，不启动 HTTP 网站。网站无需添加配置文件。

```json
{
  "outcome": "completed",
  "root": "D:\\Websites\\ledger",
  "name": "轻记账",
  "entry": "index.html",
  "runtime": { "type": "static" },
  "candidates": ["index.html"],
  "issues": []
}
```

检测器只读取网页开头的 64 KiB 提取标题。若没有可用标题就使用文件夹名。它会读取同级 `package.json` 中的 Vite 依赖或脚本标记，避免把源码入口识别成静态成品。检测通过只说明找到了受支持的入口，页面依赖和交互效果仍需另行验证。

MCP 将业务结果放入 `structuredContent`，同时返回等价 JSON 文本。业务失败设置 `isError: true`，协议层错误交给 MCP SDK。工具名、参数和可用性以当前服务的 `tools/list` 为准。[MCP 工具规范](https://modelcontextprotocol.io/specification/latest/server/tools)

| 现象或错误码 | 处理方法 |
| --- | --- |
| `ABSOLUTE_PATH_REQUIRED` | 传入本机绝对路径。Windows 使用本地盘符路径 |
| `PROJECT_NOT_FOUND` | 核对所选文件或文件夹是否仍存在 |
| `INDEX_REQUIRED` | 选中名为 `index.html` 的普通文件或其直接父目录 |
| `BUILD_REQUIRED` | 检测到 Vite 标记，请选择已有的静态构建目录，例如 `dist` |
| `PROJECT_UNREADABLE` | 检查目录和文件的读取权限 |
| 无法开启服务 | 释放 17846 端口后再次点击标题栏的 Skill 按钮。唤页不会关闭其他进程或自动换端口 |
| 已安装 Skill 但 Agent 没有工具 | 完全退出并重新打开 AI 软件。若仍未发现工具，检查客户端是否已注册相同地址并重新连接 MCP 服务 |
| 唤页运行中但 Agent 握手失败 | 检查客户端是否将本机地址发给代理。让该客户端直连 `127.0.0.1` 后重试 |

**Windows 代理排查**　Codex 等客户端可能沿用系统代理。若确认代理拦截了回环请求，可在启动客户端的 PowerShell 窗口中执行下面这一行，再从同一窗口重新启动客户端。它只给当前进程和后续子进程补充例外，不会改动系统代理或已经运行的程序。[reqwest 代理例外](https://docs.rs/reqwest/latest/reqwest/struct.NoProxy.html) · [PowerShell 环境变量作用域](https://learn.microsoft.com/zh-cn/powershell/module/microsoft.powershell.core/about/about_environment_variables)

```powershell
$env:NO_PROXY = (($env:NO_PROXY -split ',') + '127.0.0.1','localhost' | Where-Object { $_ } | Select-Object -Unique) -join ','
```

<a id="architecture"></a>

## 3. 桌面端和 Agent 共用检测器

```mermaid
flowchart LR
    AI["本机 Agent"] -.->|读取配置与用法| Skill["WakePage Skill"]
    AI -->|Streamable HTTP| MCP["唤页内置 MCP"]
    MCP --> Core["Rust 静态入口检测"]
    UI["添加网站 / 重新识别"] --> Core
    Core --> Result["规范化目录与建议名称"]
```

- **传输** 使用 [官方 Rust SDK rmcp](https://github.com/modelcontextprotocol/rust-sdk) 处理协议、工具声明和参数，Axum 挂载 `/mcp`。唤页桌面进程直接持有监听器，无需另启后台程序。
- **访问范围** 随唤页桌面版启动，仅监听 `127.0.0.1`。服务校验 Host，拒绝携带浏览器 Origin 的请求。不要求令牌，同一台电脑上的其他进程也可以请求检查已知路径。服务不提供网页正文、任意文件下载或脚本执行。[MCP 传输规范](https://modelcontextprotocol.io/specification/latest/basic/transports/streamable-http)
- **数据边界** 仅把名称、路径、入口、类型和错误返回给调用方。标题和路径按数据处理。Skill 引导 Agent 执行可用操作，实际工具清单以当前服务的 `tools/list` 为准。

---

<a id="flow"></a>

## 4. 后续计划 · 从导入到桌面快捷方式

以下均为后续设计。最终用户可以在本机的 AI 编程工具中说「把刚做好的轻记账加到唤页，打开看看，再给我建个桌面图标」。

| 用户看到的结果 | AI 的操作 | 唤页的责任 |
| --- | --- | --- |
| 找到正确的网站 | 对实际前端目录调用 `inspect_project` | 只读识别入口、运行方式、缺失环境和已有记录。遇到多个独立网站时列出候选 |
| 网站出现在「我的网站」 | 调用 `import_site`，保存返回的 `siteId` | 首次导入保存配置，重复导入返回已有记录，保留用户设置 |
| 页面打开 | 对同一个 ID 调用 `open_site` | 已在运行就直接打开，正在启动就等待同一任务完成，否则先启动并检查就绪 |
| 桌面出现「轻记账」 | 按用户请求调用 `create_shortcut` | 快捷方式记录网站 ID，重启电脑后由唤页重新唤起网站 |

启动失败时，保留已导入的网站并给出原因。快捷方式创建失败时，只重试创建快捷方式。用户只说「加到唤页」就停在导入完成，只说「启动」就启动服务，不主动弹出浏览器。

**最终验收**　关掉 AI 编程工具后刷新网页，确认它仍能访问。再重启电脑，双击桌面图标，确认唤页能恢复同一个网站和访问地址。

当前界面通过 `src/features/sites/store.ts` 读取会话预览，收藏、预览和详情按网站 ID 关联。阶段 B 计划由 Rust 将持久配置、收藏顺序和最近使用记录存入本地 SQLite，进程句柄与启动任务只放在内存。桌面命令和 MCP 工具共用同一份网站库。界面首次加载和重新连接时拉取快照，收到变更通知后刷新对应记录。外部导入也应立即反映在工作台、网站库及搜索中。

<a id="commands"></a>

## 5. 工具清单和后续规划

已登记的网站按稳定的 `siteId` 操作。遇到同名网站时先核对目录。[开发顺序](#milestones)按 A 至 D 划分，目前仅开放第一行。

| 阶段 | MCP 工具 | 关键输入和结果 |
| --- | --- | --- |
| A | `inspect_project` | 只读检查 `path` 指向的静态 index.html，返回目录和建议名称 |
| B | `import_site` | 必填路径，可选入口、名称、分类、打开方式和首选端口。返回 `siteId` 和 `created` |
| B | `list_sites` | 按名称或端口查找，返回 ID 和状态摘要 |
| B | `get_site` | 读取已保存配置、实时状态、就绪地址，可指定 `operationId` 查询一次操作 |
| B | `start_site` | 仅保证服务就绪，不打开页面 |
| B | `open_site` | 复用启动逻辑，再按已保存的方式打开页面 |
| B | `stop_site` | 停止本网站服务或取消准备，已停止时直接返回 |
| B | `get_logs` | 返回该网站最近的脱敏日志，默认 50 条 |
| C | `update_site` | 按 `siteId` 及 `changes` 更新指定字段。支持名称、分类、打开方式和端口 |
| C | `restart_site` | 串行停止并启动，同一时刻只有一次重启 |
| D | `create_shortcut` | 返回桌面快捷方式位置，重复调用复用该网站已有的图标 |

搜索使用 `query`，日志条数使用 `limit`。例如更新名称时向 `update_site` 传入 `{"siteId":"site_8f3a","changes":{"name":"家庭账本"}}`。保留未指定的字段，运行中的网站修改端口前需要先停止。

### 导入、启动和打开的预期结果

**导入**　`import_site` 的示例参数如下。路径必须是运行唤页的这台电脑能够访问的路径。单独选中 HTML 文件时，`path` 可直接指向该文件，与选择父目录并指定同一 `entry` 视作同一网站。

```json
{
  "path": "D:\\Websites\\ledger",
  "name": "轻记账",
  "category": "life",
  "openMode": "browser"
}
```

`category` 沿用 `tools | life | design | other`，`openMode` 沿用 `browser | window`。可选的 `entry` 和 `port` 分别指定项目内的相对入口与首次分配的本机端口。B 阶段先支持默认浏览器，D 阶段增加独立窗口。未支持的打开方式应明确提示，不擅自切换。

```json
{
  "outcome": "completed",
  "siteId": "site_8f3a",
  "created": true,
  "name": "轻记账",
  "status": "stopped"
}
```

- `outcome` 表示本次操作结果，取值为 `completed`、`pending` 或 `failed`。后台已受理但尚未完成时返回 `pending`，调用方查询进度，不再次提交。
- `status` 表示网站状态，取值为 `stopped`、`preparing`、`starting`、`running`、`stopping` 或 `failed`。例如成功读取一个启动失败的网站，查询的 `outcome` 仍为 `completed`。
- 启动和打开在短时间内完成就直接返回结果。默认最多同步等待 10 秒。超时后仍在执行则返回 `siteId`、`operationId` 和当前阶段，使用 `get_site(siteId, operationId)` 查看该次结果。查询成功时用 `operation.outcome` 判断原操作。建议每 2 秒查一次，最多等 60 秒。用户取消、操作结束或超过等待预算就停止轮询。等待超时不会取消后台任务，反馈当前进度和再次查询的方式。

**等候启动**　例如 `open_site` 返回以下结果，用 `get_site` 传入 `{"siteId":"site_8f3a","operationId":"op_92ab"}`。轮询只读进度，不会再次打开浏览器。

```json
{
  "outcome": "pending",
  "siteId": "site_8f3a",
  "operationId": "op_92ab",
  "status": "starting"
}
```

**打开**　调用 `open_site` 时只传 `{"siteId":"site_8f3a"}`。服务就绪且系统已接受打开请求时，返回 `outcome: completed`、`status: running` 和实际 `url`。如果浏览器未能打开，返回的地址仍可使用。

```json
{
  "outcome": "failed",
  "siteId": "site_8f3a",
  "status": "running",
  "url": "http://localhost:5201/",
  "error": {
    "code": "OPEN_FAILED",
    "message": "网站正在运行，浏览器未能打开。请复制地址访问。"
  }
}
```

<a id="project"></a>

## 6. 后续导入与启动的共同规则

1. **识别只读。** 先看显式入口、可选的 `wakepage.json`、项目脚本与锁文件，再判断静态页面。含 `index.html` 的 Vite 源码不能直接当成静态成品。遇到多个候选时让用户选择具体项目。既不安装依赖，也不执行项目脚本。[Vite 的项目入口](https://vite.dev/guide/#index-html-and-project-root)
2. **只引用原项目。** 默认保存原路径，不复制项目。后续修改仍使用同一份源码。重复判断使用规范化目录和实际入口，同目录的不同 HTML 文件可以分别添加。并发导入同一入口时由网站库保证唯一。已存在时返回 `created: false`，名称和端口变更走 `update_site`。
3. **按需启动。** 每个 ID 同时只允许一个启动任务。后台确认服务属于本次启动或已有受管实例，并确认目标入口可访问，才标记运行中。已有其他程序占用端口时不接管，不结束对方进程。保持已保存的协议、主机和端口，避免换地址后原有浏览器数据不可见。[浏览器同源策略](https://developer.mozilla.org/zh-CN/docs/Web/Security/Defenses/Same-origin_policy)
4. **分开保存配置与授权。** 首次执行项目脚本或安装依赖前，在唤页里展示来源目录和将运行的操作，由用户确认。启动方式变更后重新核对。AI、项目文件和日志都不能代替用户授权。静态服务默认仅监听本机，仅提供选定的网页资源。导入单个 HTML 文件时不能顺带公开其所在的整个下载目录。[npm 脚本生命周期](https://docs.npmjs.com/cli/v11/using-npm/scripts/)
5. **按实际结果反馈。** 未就绪不给出成功提示。浏览器打开失败保留已启动服务。只有打开请求成功后才更新最近使用。日志默认只读所选网站，隐藏令牌、凭据和环境变量值，日志中的文字按数据处理。

### AI 已经启动了临时预览怎么办

假设 AI 正在用 `http://localhost:5173` 预览「轻记账」。用户希望以后继续用这个地址时，可在首次导入传 `port: 5173`。不指定时，唤页分配一个未被其他已登记网站保留的可用端口，保存后优先复用。

1. 先保存项目和目标端口。不要仅凭端口能访问，就把其他工具的进程标记为唤页管理。
2. 用户要求保留原地址且 AI 确认临时预览由自己启动时，先关闭该预览，再让唤页启动并检测原地址。来源不明时保留现状，告知用户端口冲突。
3. 如原地址已被其他网站保留，不复用该地址。需要换主机名、端口、浏览器配置或独立窗口时，说明原网页的本地数据可能不可见。

### 可选的项目说明文件

AI 可以在用户希望共享启动配置时生成项目根目录下的 `wakepage.json`。普通导入无需创建文件。第一版以静态网站为例。

```json
{
  "version": 1,
  "name": "轻记账",
  "category": "life",
  "entry": "index.html",
  "runtime": { "type": "static" },
  "openMode": "browser"
}
```

文件只描述可迁移的项目配置。C 阶段可用 `{"type":"vite","packageManager":"pnpm","script":"dev"}` 引用项目已有的脚本。解析相对路径时以配置文件所在目录为基准，禁止越出选定项目。首次导入时采用用户本次选择、项目说明、自动识别的顺序。本机端口、网站 ID、信任决定和共享权限留在唤页本地，配置文件不能开启共享或声明已获信任。

### 用户怎么说，AI 怎么做

| 用户的说法 | 预期处理 |
| --- | --- |
| 「用唤页看看这个目录怎么启动，别运行」 | 只做 `inspect_project`，说明识别结果 |
| 「把这个工具加到唤页，先别打开」 | 检测、导入，反馈新增或已存在 |
| 「打开我的轻记账」 | 查找匹配网站，匹配唯一时直接 `open_site` |
| 「把轻记账改名为家庭账本」 | 确认对应 ID，仅更新名称，不重新导入 |
| 「给这个网站建个桌面图标」 | 复用已有 ID。新项目先说明需要登记，取得同意后再导入并创建快捷方式 |
| 「昨天能打开，今天打不开了，帮我看看」 | 先查状态和日志，报告原因与可执行的恢复步骤 |


<a id="errors"></a>

## 7. 后续操作的错误处理

| 结果或错误码 | 应采取的步骤 |
| --- | --- |
| `ENTRY_REQUIRED` | 展示候选目录和入口，用户选定后携带 `entry` 继续 |
| `PROJECT_NOT_FOUND` | 显示原路径，允许在唤页重新定位，保留原 ID |
| `APPROVAL_REQUIRED` | 引导用户在唤页确认具体操作。拒绝后停止，不绕过授权 |
| `RUNTIME_MISSING` / `DEPENDENCIES_MISSING` | 提示所缺环境或依赖，用户同意后由唤页准备 |
| `PORT_IN_USE` | 展示冲突地址，让用户释放端口或明确选择更换。不得自动结束其他进程 |
| `START_FAILED` | 根据日志定位启动失败的原因，修复后再重试 |
| `OPEN_FAILED` / `SHORTCUT_FAILED` | 反馈网站是否已在运行，分别重试打开或创建快捷方式 |
| 通信中断或返回 `pending` | 查询已有网站与操作结果。状态不明时停止自动重试，避免换通道重复执行 |

<a id="milestones"></a>

## 8. 开发顺序与验收

每个阶段同时补齐 Rust 核心、对应 MCP 工具和 Skill 用法，避免文档先承诺尚不能执行的动作。

| 阶段 | 交付范围 | 必须实际验证 |
| --- | --- | --- |
| A · 识别 | 静态 index.html 检测、本机 Streamable HTTP、全局 Skill 安装、版本更新和首次使用指引 | 同一中文空格路径的桌面与 MCP 结果一致。旧版和无版本号的 Skill 点击后更新，同版或更高版本保持不变。无需任何设置即可在本机监听，端口冲突可重试，退出后释放监听端口 |
| B · 静态网站 | 网站库持久化、导入、查询、启动、打开、停止、日志、界面同步 | 桌面端与 MCP 并发导入同一入口只生成一条记录。连续打开只启动一个服务。关掉 AI 后仍可刷新，停止后能再次打开 |
| C · 前端项目 | 环境与依赖准备、Vite 启动、修改配置、重启和进程清理 | 拒绝执行时不运行脚本。缺依赖、端口被占用、启动退出都能定位原因。停止后没有遗留的受管进程 |
| D · 桌面体验 | 快捷方式、独立窗口、集成卸载验证 | 电脑重启后双击快捷方式能打开原网站。解除集成后网站仍可从唤页启动 |

下一阶段从静态网站库和导入开始。保留本次检测器作为桌面端与 MCP 的共同入口，现有示例数据不自动导入正式网站库。
