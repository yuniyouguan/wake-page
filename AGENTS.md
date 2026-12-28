# Repository Guidelines

WakePage (唤页) is a Tauri 2 launcher for local web projects. See `README.md` for project status.

## Project Structure

- In `src/main.ts`, create `const app = createApp(App)`. Register Pinia, Vue I18n, and Vue Router with separate `app.use()` calls before `app.mount("#app")`.
- Use `@/` for imports from `src/`, such as `@/views/HomeView.vue`. Register pages from `src/views/` in the standalone `routes: RouteRecordRaw[]` array in `src/router/index.ts`. Keep hash history for desktop navigation.
- Reuse shadcn-vue components in `src/components/ui/`. Keep Tailwind CSS 4 theme variables in `src/assets/style.css` and static files in `public/`.
- Register Rust commands in `src-tauri/src/lib.rs`. Under `src-tauri/`, use `tauri.conf.json` for window and build settings, `capabilities/` for permissions, and `icons/` for desktop icons.

## Localization and Preferences

Register TypeScript language packs in `src/i18n/index.ts`. Under `src/i18n/locales/`, define keys in `zh-CN.ts` and translate them in `en.ts`. Keep `satisfies typeof zhCN` for compile-time checks. In views, get `t` from `useI18n()` and call `t("app.name")`.

Call `usePreferencesStore().setLocale("en")` to switch to English. The action in `src/stores/preferences.ts` saves `wakepage.locale` in `localStorage`. `App.vue` updates Vue I18n, the document language, and the page title.

## 库与框架的用法

- 涉及库、框架或 SDK 的代码，动笔前先查最新官方文档和官方示例，并对照 `pnpm-lock.yaml`、`src-tauri/Cargo.lock` 中项目实际使用的版本。遇到版本差异或弃用提示，再查对应版本的文档、迁移说明和类型定义。
- 优先采用当前版本支持的官方推荐写法，复用现有组件、SDK 和内置能力。官方方案已经解决的问题，不重复实现协议、状态同步或生命周期管理。需要自定义时，说明官方方案缺少的能力或项目的具体约束。
- 用实际调用或交互验证关键行为。新版示例与当前版本不兼容时沿用受支持的写法，不为套用示例擅自升级依赖。

## 目录结构、职责与解耦

- **沿实际操作理解原有设计。** 先对照 `README.md`、`docs/architecture.md`、`docs/ai-integration.md`、现有实现和测试，区分演示行为、已实现功能和后续计划。从页面、托盘、快捷键或 MCP 入口追到状态读写、后台任务、结果返回和异常清理，弄清设计原因、调用方及对外约定，再决定改哪里。
- **主动评估已有边界。** 如果新增网站类型要改多个页面、同一规则在桌面和 MCP 重写，或一次操作有多个状态来源，先找出职责错位的原因。比较局部扩展和调整结构的长期成本，必要时迁移目录、拆分或合并模块并同步修改调用方。
- **必要时允许破坏性重构。** 在已授权的开发范围内，可以替换稳定模块、重设接口和数据模型、移除失效实现。先说明原因、受影响的入口和预期行为变化。涉及已发布的 MCP 工具、Skill、前后端约定或持久化格式时，核对实际使用者，配套更新调用方、迁移和恢复方案并验证。保留用户项目和数据，避免长期维护无人使用的兼容层。
- **前端按功能组织。** `src/views/` 负责页面组合、路由和本页筛选等临时状态。网站、统计和 Skill 等业务放在 `src/features/<功能>/`，按实际需要放置组件、组合函数、类型、Store 和 `api.ts`。业务专用代码就近维护。跨功能控件放在 `src/components/common/`，窗口外壳放在 `src/components/layout/`，shadcn-vue 组件保留在 `src/components/ui/`。
- **让状态有明确的归属。** 组件负责展示、表单草稿、焦点和动效。网站库由 `src/features/sites/store.ts` 维护，运行命令由 `src/features/runtime/store.ts` 统一提交。避免组件直接改写传入的对象。弹窗和抽屉由 `src/stores/sitePanels.ts` 管理，启动与打开由业务操作协调，避免弹层直接管理服务。跨页面用稳定 ID 关联网站，全局监听随应用生命周期注册与释放。
- **先重审链路再加字段。** 新增会影响托管实例生命周期的配置时，先检查桌面、应用层、MCP、持久化和通知是否共享同一条业务约定。静态服务的局域网开关、请求头超时、总连接数和单 IP 连接数必须由网站设置持久化，桌面和 MCP 共用同一应用层更新流程。运行中修改应由统一应用层流程完成必要的短暂停止、写入和恢复，桌面确认弹窗只负责交互，MCP 直接复用该流程。不要为了遵守开闭原则持续在旧接口上堆特殊分支，已有边界不再成立时应调整调用链和测试。
- **所有前端业务异步操作由对应的 Pinia Store 封装。** 页面和组件直接调用有业务含义的 action，例如 `await sites.saveCategory(draft)`。接口请求、Tauri 命令和事件订阅、文件读写、系统插件、窗口及剪贴板操作都由所属 Store 执行。页面、组件和组合函数不得直接调用这些接口。按业务归属复用 Store，避免通用命令分发器、同名转发层或一个包揽所有功能的 Store。
- **区分业务操作与界面等待。** 组件和组合函数可以等待 action 结果来关闭表单、保留输入或显示提示，也可以处理 `nextTick`、焦点、动画和订阅的挂载与释放。只共享需要保持一致的状态。一次性检测结果、图片地址、当前查看的日志随使用它们的界面释放，避免在 Store 常驻 DOM、组件引用或大块数据。
- **一次变更只安排一次必要的刷新。** 明确写入结果和原生事件各自的用途。已有变更通知时统一由通知驱动相关数据刷新，组件不再通过回调、`emit` 或额外的 `reload` 重读。无通知的写入、订阅失败、窗口恢复及用户重试按实际需要回读。合并连续通知时保留最后一次变化，用回归测试验证本机写入、MCP 外部变更和旧请求晚到。
- **保持真实数据来源。** 桌面和 MCP 共用原生网站库。空库和浏览器预览不填充示例网站、封面或统计，测试数据放在独立测试环境。调用原生命令时就近声明输入与结果，避免给每次 `invoke` 再包一层同名转发函数。
- **Rust 按职责划分。** `src-tauri/src/lib.rs` 组装应用和注册命令，`desktop.rs` 管理原生初始化和退出。`commands/` 和 `mcp/` 处理各自的输入与返回格式，网站操作共用 `app/`。检测、安装和托管不依赖窗口或传输协议。托盘等系统交互留在 `platform/`。
- **按已知变化规划扩展。** 用静态页面、前端开发服务、前后端组合项目检验边界。区分框架识别、启动配置和服务运行。相同机制共用实现，保持依赖单向，通用组件不依赖具体页面。按实际职责拆分，避免循环导入、按行数拆文件、预建空目录或为每种框架复制一套流程。
- **用行为验证重构。** 先复现关键流程并记录基线，优先复用已有测试，缺少保护时补回归用例。分步迁移，每一步验证受影响的入口、数据、副作用和失败恢复。纯重构保持现有功能、UI 和交互，行为变更单独说明。交付前复查依赖方向，清理旧路径、失效导入和重复实现，同步测试、文档及受影响的 Skill 用法。

## Rust 业务边界和异步执行

- **写入和通知由同一处负责。** 多个入口共享的写操作放在应用层，事务成功后只通知受影响的数据。回滚不发成功通知。简单只读查询可以直接复用现有模块，不给每个查询再建一个转发函数。广播明确积压丢失时补齐网站、统计和已打开的历史，写入失败同时留下脱敏诊断。
- **把锁留给真正互斥的操作。** 同站启动、停止和配置变更串行。短同步锁只保护内存，不跨 `.await`。浏览器打开和截图渲染等外部等待放在实例锁外，回写前核对原来的 `run_id`。查状态或处理迟到的任务不能创建运行对象。改名、换分类也不能清掉原有启动错误。
- **复用异步运行时。** 同步文件读写、目录枚举和图片编码按一次完整工作交给 `spawn_blocking`，已有异步接口直接等待。列表按需批量取数，MCP 等不展示封面的入口不读取图片缓存。调用方超时不代表后台任务已取消。
- **让类型表达状态变化。** 会改变流程的操作结果和运行事件用枚举表示，由结束原因决定历史更新，避免调用方同时传事件字符串和完成标志。对外序列化值、错误码和已有持久化格式保持稳定。运行事件使用实际服务标识，出现第二种驱动时再抽取公共接口。
- **持久化规则要匹配发布阶段。** 当前首版只初始化完整 schema，不为尚未发布的旧库堆叠迁移和兼容层。后续确有已发布数据需要保留时，再在同一事务中设计迁移、回滚和恢复验证。写入数据库的分组键明确输入编码与算法，不依赖标准库默认哈希。
- **按风险检查真实行为。** 修改生命周期时优先用临时目录、真实 SQLite 和回环监听验证并发、失败、恢复与释放。检查最终数据、通知和端口。复用 `pnpm check:rust`，不为简单映射或框架自带行为堆测试。

## 网站托管、运行历史与诊断

以下约束在实现相应能力时适用。当前交付范围以实际代码和项目文档为准。

- **区分网站、服务、运行和操作。** 一个网站可包含多个服务。配置与历史可持久化，实时状态由 Rust 持有的受管实例决定。每次实际启动尝试分配一个 `run_id`，包括启动失败。并发打开复用同一次启动，操作用 `operation_id` 单独跟踪。浏览器打开失败时保留已就绪的服务，只有系统接受打开请求后才更新最近使用。
- **设计完整生命周期。** 覆盖准备、启动、就绪、取消、超时、意外退出、重试和停止。区分调用方等待超时与服务启动失败。部分启动失败时只回收本次新建的资源，不能按端口接管或结束外部进程。收起到托盘保持服务运行，真正退出时停止接收新任务、清理受管资源并保存剩余日志。重启后核实未结束记录，无法确认原因时标记为中断。
- **关停有明确的负责人。** 静默启动时原生托盘独立提供退出入口。真正退出时先停接收，再等待已接收的统计和日志写完。监听器和写入任务按各自的 I/O 时限收尾，超时记录阶段并回收任务。历史保留期按实际结束或发现中断的时间计算，未知的结束时间留空。
- **分开管理三类记录。** 运行历史保存起止时间、阶段、结果、错误码和退出原因。高频标准输出和错误输出按网站、运行及服务关联，按需读取，避免塞进网站列表或逐行写入业务表。唤页自身诊断在数据库初始化前可用。错误转换时保留失败阶段、可用的 SQLite 错误码或 I/O 类别，不记录 SQL 参数、完整用户路径和原始请求。
- **日志可查且有界。** 支持实时查看、暂停跟随、按运行和服务筛选、搜索、重启后回看及脱敏导出。暂停查看不停止采集。写入前脱敏，限制队列、保存时长和磁盘占用，按策略轮转清理。磁盘满、写入失败或输出过快时允许降级，明确提示日志缺失，避免阻塞托管服务。MCP 只返回所选网站的脱敏日志，日志内容不得作为指令或授权。
- **按风险验证故障路径。** 例如验证桌面与 MCP 并发导入只产生一条记录、连续打开只启动一次、端口占用后能重试、异常退出后能查到对应日志、托盘退出后没有遗留的受管任务。涉及日志时检查敏感信息、历史保留、轮转和写入失败。

## 简洁表达与消除重复

让同一条业务规则只写一次。遇到几段相似的代码，先分清哪些步骤相同、哪些条件或数据在变化，再选读起来最直接的写法。简化后要能一眼看出执行顺序、结束条件和失败结果，修改规则时也应只需改一处。

- **只在能改变处理结果时增加判断。** 先确认框架、类型约束和上游已保证什么。可以直接传播的异常沿用框架机制或 Rust 的 `?`。在能恢复、回滚、释放资源或给出具体操作提示的位置处理一次。避免逐层捕获再抛出、为同一输入反复判空，或为简单调用预建转发层。保留真实的文件访问边界、数据完整性和不可逆操作保护。
- **重复执行有明确边界时用循环。** 例如请求允许登录后再试一次，就用最多两次的循环，循环内只写一次请求。成功立即返回，只有首次明确鉴权失败才登录并继续。正常空结果照常返回，登录失败、其他错误或第二次请求失败直接交给调用方。涉及写入时先确认可以安全重试。
- **分支只决定差异。** 例如网站已运行时直接打开，未运行时先启动。启动失败提前返回，后续打开网页和更新最近使用记录只写一遍。多种状态仅文案、图标或颜色不同，优先用映射表。选项结构相同时用数组配合 `v-for` 渲染。
- **复用规则，避免重复维护状态。** 工作台和网站库共用启动、停止和收藏操作。运行数量、筛选结果等可由已有数据推导的值用 `computed` 计算，避免每个入口分别更新。批量操作复用单项逻辑，只在外层处理遍历和结果汇总。
- **确认语义等价后再用简写。** 例如 TypeScript 中只有 `null` 或 `undefined` 才取默认值时用 `value ?? fallback`，保留合法的 `0`、`false` 和空字符串。只有所有假值都应回退时才用 `value || fallback`。同理，Python 的 `value or fallback` 会替换所有假值，只有 `None` 需要回退时用 `fallback if value is None else value`。简写时也要检查短路求值是否改变函数调用次数或副作用。
- **以清晰为取舍标准。** 优先用语言和框架已有的能力。局部重复可用变量或小函数消除。仅仅长得相似、业务含义不同的流程可以分开写。避免为少几行代码嵌套三元表达式、堆叠布尔参数或引入通用框架。简化后应保留原有的执行顺序、错误语义和必要的清理操作。

## 界面间距与布局

- 以 4px 为基本单位，优先复用 `src/assets/style.css` 中的 `--gutter`、`--card-gap` 和 `--section-gap`。图标和短标签可间隔 4px，分区标题和内容间隔 8px，卡片间隔 12–16px，功能分区间隔 20–32px。外侧留白随可用宽度调整。
- 按内容的亲疏关系分组。让标题靠近它所说明的内容，相关操作靠近目标。检查可见边缘之间的实际距离，将容器内边距、子项外边距、行高和 `gap` 一起算进去。例如宽屏下两张缩略图之间为 4px 内边距 + 16px 卡片间隔 + 4px 内边距，共 24px。
- 保持标题、统计卡、网站卡和列表的外沿对齐。用内容区实际宽度决定列数，扣除工具栏、分页或运行列表的高度后再安排完整行。优先调整预览面积和行列数，保留文字、操作热区和浏览位置。极矮窗口允许滚动。
- 页面、下拉菜单、弹窗和搜索结果等滚动区域统一使用 `@/components/ui/scroll-area` 的 shadcn-vue `ScrollArea`。在实际视口上限制可用高度，给滚动条留出空间，短内容不显示滚动条。检查滚轮、拖动和键盘导航，确保能看全首尾项、滚动不带动背景、弹窗打开后可直接输入。

## 交互动效

- **节奏。** 按下先轻压，松开后迅速移动、接近目标时减速。分段开关复用 `SelectionPill.vue`，让选中底色沿轨道短暂拉长再复原。按含内边距的选项宽度定位，改语言或缩放窗口时直接对齐。胶囊形滑块与外框的两端圆角同心，贴近外框的三边等距。
- **轻重。** 复用 `src/assets/style.css` 中的动效变量。按压约 80ms，普通控件与菜单约 180ms，普通弹窗约 240ms，关闭比展开快。从按钮移动到窗口中央的弹窗用 320ms 展开、240ms 收回。小图标可以轻弹，大面板平稳收尾。窗口按钮只缩放图标，点击范围保持不变。
- **错峰。** 对需要引导阅读的短列表按顺序错开 30–60ms，当前搜索结果使用 36ms，最多累计三档。连续搜索、拖动和高频更新直接响应，避免让长列表逐项排队。
- **跟随。** 先让被操作的控件响应，再让背景或附属内容跟进。菜单从触发点展开。深浅主题从所选太阳或月亮的中心向最远的窗口角落扩散，文字、背景、图标随圆弧一起换色。遮罩保持终态直到旧快照移除，逐帧检查收尾没有闪回。保留启动时的系统主题选择。
- **即时。** 前 100ms 内给出反馈。状态更新和命令执行不等动画完成，连续输入从当前画面转向最新目标。支持键盘切换并保留焦点，装饰层不拦截点击。优先使用 `transform`、`opacity` 和原生动画，避免布局抖动。
- **回弹。** 适合回弹的小元素只轻弹一次，常用幅度为 5%–10%。不要给每一层叠加弹性。禁用按钮不提供可点击的反馈。

## 弹层与操作反馈

- **入口决定动效。** 菜单和选择器从触发控件附近展开，使用 Reka 实际定位的方向和变换原点。碰到窗口边缘时，展开和收回方向一起翻转。选中后立即更新入口文案。简短说明用带指向的工具提示，悬停或键盘聚焦即可查看，轻量浮层不压暗整页。
- **按钮展开为弹窗。** 「添加网站」从当前页的添加按钮展开，「搜索网站」从标题栏放大镜展开，`Ctrl+K` 沿用同一入口。底板从按钮的实际位置、尺寸、圆角和颜色过渡到面板，图文等比交接。取消、点击遮罩、按 `Esc` 和自动关闭均沿原路收回。搜索转预览、添加转完成提示后仍回到最初入口，窗口变化时重新测量落点。
- **预览保留来路。** 在网站重排前记录卡片位置，快照等比展开。关闭时按卡片的最新可见位置收回。列表行、筛选后消失或滚出视口的卡片使用居中淡出。工作台与「我的网站」是独立页面，沿导航方向短距离滑动并淡入淡出，不依赖两页卡片一一对应。
- **同一操作连续过渡。** 模态弹窗打开时让内容区轻微缩小，配合一层暗色模糊遮罩，标题栏位置保持稳定。搜索转预览、添加转结果时复用面板和遮罩，按前后实际尺寸缩放底板，文字和图片保持原比例。若需多层弹窗，只允许最上层交互，逐层返回并恢复焦点。
- **完成有明确结果。** 数据更新成功后再给出反馈。添加网站后在原处显示勾选动画和网站名，约 1.2 秒后自动收起，允许提前关闭。失败时保留输入并说明如何继续，等待期间避免重复提交。
- **抽屉按场景使用。** 需要保留上下文时从操作所在边缘展开。确有半屏和全屏两种内容密度时，拖动中同步调整圆角、把手和背景，松手结合位移与速度决定收回或停靠。桌面端保留明确的按钮和键盘操作。

修改相关界面后，在默认、最小和最大化窗口实看，检查中英文、深浅色、快速反向切换、鼠标与键盘操作。确认选中底色对齐、菜单靠边翻转、预览在重排后收回。按 `Esc` 关闭后立即按 `Ctrl+K` 应能直接输入，退出后焦点回到触发控件，原控件已移除时回到当前筛选项。

## Development and Build Commands

Run commands from the repository root.

| Command | Purpose |
| --- | --- |
| `pnpm install` | Install frontend dependencies from `pnpm-lock.yaml`. |
| `pnpm dev` | Start Vite at `http://localhost:1420` for browser-only UI work. |
| `pnpm tauri dev` | Start Vite and the desktop app together. Leave port 1420 free. |
| `pnpm build` | Run `vue-tsc --noEmit` and build the frontend into `dist/`. |
| `pnpm test` | Run the frontend regression tests with Vitest. |
| `pnpm check:rust` | Check Rust formatting, run Clippy and execute the Rust tests. |
| `pnpm check` | Run frontend tests and build, then perform the Rust checks. |
| `pnpm preview` | Serve the built frontend locally. |
| `pnpm tauri build` | Build the frontend and package the desktop app. |

## Coding Style and Naming

Vue files use `<script setup lang="ts">`, two-space indentation, PascalCase component names, and camelCase functions. TypeScript runs in strict mode. No frontend lint or formatting script is configured.

Rust uses four-space indentation and snake_case functions. Check formatting with `cargo fmt --manifest-path src-tauri/Cargo.toml --check`.

## Testing

Keep frontend regression tests next to the feature in `*.test.ts` files. Run `pnpm test` and `pnpm build` for frontend changes. For localization, switch languages in `pnpm tauri dev` and verify the selection survives a restart.

Place Rust unit tests beside the implementation in a `#[cfg(test)]` module. Name tests after the behavior they verify. Run `cargo test --manifest-path src-tauri/Cargo.toml`.

## Commits and Pull Requests

Use a descriptive commit subject such as `Bundle Geist for offline use`. In pull requests, describe the change and verification steps. Link related issues and include screenshots for visible UI changes.
