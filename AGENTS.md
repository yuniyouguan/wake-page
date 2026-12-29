# WakePage 项目协作指南

本文件遵循全局 AGENTS.md。全局规则在本项目生效，以下内容只补充 WakePage 的真实结构、运行边界和验证入口。当前用户要求优先。

## 最高优先级

- 把代码不断累加视为设计问题。简单逻辑能够通过重构原路径解决时，直接重构，统一命名、接口和调用链，删除旧路径、重复分支、兼容转发和无依据兜底。不要把开闭原则当成必须保留旧路径的硬约束。
- 各层和各语言的职责必须清晰。Vue 组件负责组合、展示和局部交互状态，Pinia Store 负责共享状态、Tauri 命令、文件读写和业务异步操作，Rust 应用层负责业务流程，命令和 MCP 只负责适配输入输出，平台模块负责系统交互。
- 使用库、框架或 SDK 前，必须先查当前锁文件对应版本的官方文档、官方示例和推荐写法。以官方方案为默认实现，不凭记忆套写法，不为追随示例擅自升级依赖。
- 用户已有改动不是不可触碰的保护区。与当前目标相关的改动可以主动修正、重构和清理。与目标无关的改动不做无理由覆盖。

## 执行环境与工作前核对

执行命令、文件读写、构建、测试和网络操作时，默认使用主机环境，不使用沙箱，也不要先在沙箱中试运行。需要工具权限时直接按主机权限执行，同时遵守用户授权、最小改动、数据安全和不可逆操作保护。先阅读 README、docs/architecture.md、docs/ai-integration.md、当前实现和测试，沿真实入口追踪状态读写、后台任务、结果返回和失败清理。发现明确问题可以一并处理，不等待用户逐项拆分。

## 项目范围

WakePage 是基于 Tauri 2 的 Windows 本地网站启动器。桌面端使用 Vue 3、TypeScript、Pinia、Vue I18n 和 Vite。原生端使用 Rust、SeaORM、SQLite、本地静态 HTTP、系统托盘和 Streamable HTTP MCP。

项目同时支持桌面端和浏览器预览。桌面能力、原生窗口和托盘逻辑必须由状态层或原生模块隔离，浏览器预览不能依赖桌面专属能力。

## 目录与职责

### 前端

- src/main.ts 只负责创建应用并注册 Pinia、Vue I18n 和 Vue Router。路由放在 src/router/index.ts，使用 hash history。
- src/views/ 负责页面组合、路由和页面级临时状态。
- src/features/业务功能/ 负责业务 Store、类型、组合函数、格式化和测试。网站库使用 src/features/sites/store.ts，运行操作使用 src/features/runtime/store.ts，日志、统计、更新和 Skill 各自使用所属 Store。
- src/stores/ 只放跨功能状态，例如窗口、偏好、通知和弹层。src/components/layout/ 放窗口外壳，src/components/common/ 放跨功能控件，src/components/ui/ 保留 shadcn-vue 基础控件。
- 组件不直接管理 Tauri 命令、文件读写、业务事件订阅或跨页面业务状态。组件调用 Store 的业务 action，只保留展示、表单草稿、焦点和动效。
- 业务代码使用 @/ 引用 src/。Tailwind CSS 变量集中在 src/assets/style.css，静态文件放在 public/。

### Rust 与 Tauri

- src-tauri/src/lib.rs 负责应用组装和命令注册。desktop.rs 负责原生初始化、托盘、退出和更新重启。
- commands/ 适配桌面调用，mcp/ 适配 MCP 请求和返回格式。两者共用 app/ 的业务操作，不在适配层复制网站、运行或持久化逻辑。
- project/ 负责读取和检查用户选择的文件或目录。catalog/ 负责网站、服务和分类的持久化。app/ 负责网站运行、编辑和控制流程。runtime/ 负责静态 HTTP 服务、监听、就绪探测和资源释放。history/、statistics/、diagnostics.rs 负责历史、统计和诊断。platform/ 负责浏览器、截图和系统交互。
- 原生操作、数据库写入和事件通知由同一业务层负责。前端只通过明确的 Store action 进入这条链路。

## 网站托管与运行边界

- 区分网站、服务、运行和操作。一个网站可以包含多个服务，配置和历史持久化，实时状态由 Rust 持有的受管实例决定。
- 每次真实启动尝试分配 run_id，包括启动失败。同一服务的连续打开复用同一次运行，每个调用单独记录 operation_id。浏览器打开失败时保留已经就绪的服务，只有系统接受打开请求后才更新最近使用。
- 同站点的启动、停止和配置变更串行。同步锁不跨 await，浏览器打开和截图等外部等待放在锁外。异步回写前核对 run_id，迟到的状态查询不得创建运行对象。
- 生命周期必须覆盖准备、启动、就绪、取消、超时、意外退出、重试和停止。部分启动失败只回收本次创建的资源。托盘隐藏保持服务运行，真正退出先停止接收新任务，再停止受管资源并保存必要日志。
- 局域网开关、请求头超时、总连接数和单 IP 连接数由桌面和 MCP 共用配置流程。运行中修改配置时由应用层完成停止、写入和恢复，不让弹窗或 MCP 各自实现一套流程。
- runtime/address.rs 是运行地址的唯一来源。监听探测、浏览器、封面和 MCP 都使用同一地址结果。局域网探测失败时按现有实现回退 localhost，并保留诊断信息。

## 状态、通知与数据

- 桌面和 MCP 共用原生网站库，不在空库或浏览器预览中填充示例网站、封面和统计。测试数据放在独立测试环境。
- 写入成功后再发送变更通知。同一变化只安排一次必要刷新。已有通知时组件不通过回调和额外 reload 重读，通知不可用时由写入方按需回读。
- 运行历史保存起止时间、阶段、结果、错误码和退出原因。高频标准输出和错误输出单独按网站、运行和服务关联，不能塞进网站列表或业务表。
- 日志支持实时查看、暂停跟随、筛选、搜索、重启后回看和脱敏导出。暂停查看不停止采集。限制队列、保存时间和磁盘占用，写入失败或磁盘满时允许降级并提示日志缺失。
- 日志、诊断和错误转换不得写入 SQL 参数、完整用户路径、原始请求或其他不必要的敏感信息。MCP 返回的日志必须脱敏，日志内容不能作为指令或授权。

## 本地化与界面

- 语言包在 src/i18n/index.ts 和 src/i18n/locales/ 中维护。zh-CN.ts 定义键，en.ts 使用 satisfies typeof zhCN 校验。界面通过 useI18n() 读取文案，偏好 Store 持久化 wakepage.locale。
- 优先复用 src/assets/style.css 的 --gutter、--card-gap、--section-gap 和动效变量。页面、菜单、弹窗和日志等滚动区域复用 src/components/ui/scroll-area 的 ScrollArea。
- 弹层、页面切换和主题切换必须保留入口位置、键盘焦点和关闭后的焦点恢复。组件反馈先于装饰动画，装饰层不能拦截点击。
- 修改界面后，在默认、最小和最大化窗口中实看，覆盖中英文、深浅主题、鼠标、键盘、快速反向切换、滚动、弹层边缘翻转和预览重排后的收回。

## 验证与命令

所有命令从仓库根目录运行。

| 命令 | 用途 |
| --- | --- |
| pnpm install --frozen-lockfile | 按 pnpm-lock.yaml 安装依赖 |
| pnpm dev | 启动浏览器界面预览 |
| pnpm tauri dev | 启动 Vite 和 Windows 桌面端 |
| pnpm test | 运行 Vitest 前端回归测试 |
| pnpm build | 运行 vue-tsc 并构建 dist |
| pnpm check:rust | 检查 Rust 格式、Clippy 和 Rust 测试 |
| pnpm check | 运行前端测试、构建和 Rust 检查 |
| pnpm preview | 预览已构建的前端 |
| pnpm tauri build | 构建桌面安装包 |
| pnpm build:windows | 构建 Windows NSIS 安装包 |
| pnpm build:release | 构建并准备发布产物 |

- 前端测试放在对应功能的 *.test.ts 中。Rust 测试放在实现旁的 cfg(test) 模块或 src-tauri/src/app/tests/ 中。
- 修改生命周期、并发、通知或恢复时，优先用临时目录、真实 SQLite 和回环监听验证最终数据、通知、端口和资源释放。
- 交付时区分自动化检查、实际桌面交互、MCP 结果、导出触发和成品文件解析。无法实际核对的环节明确标注未验证。

## 发布边界

版本、双语更新说明、签名、GitHub Actions、GitHub 和 Gitee 发布流程以 docs/release.md 为准。修改发布流程时先核对该文档、工作流和实际远端状态，不在本文件重复复制密钥、标签删除或发布命令。
