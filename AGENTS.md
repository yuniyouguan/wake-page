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

- **动笔前先划清职责。** 先看相关目录、调用入口和已有实现，明确业务规则放在哪里、状态由谁持有、哪些入口需要复用。优先扩展职责相符的模块，避免把零散逻辑堆进应用入口、页面、全局 Store 或通用工具文件。
- **前端按功能组织。** `src/views/` 负责页面组合、路由和本页筛选等临时状态。网站、统计和 Skill 等业务放在 `src/features/<功能>/`，按实际需要放置组件、组合函数、类型、Store 和 `api.ts`。业务专用代码就近维护。跨功能控件放在 `src/components/common/`，窗口外壳放在 `src/components/layout/`，shadcn-vue 组件保留在 `src/components/ui/`。
- **让状态有明确的归属。** 组件负责展示、表单草稿、焦点和动效。网站配置、启动、停止、共享、收藏和排序通过 `src/features/sites/store.ts` 的操作统一更新，避免直接改写传入的对象或在多个组件里操作同一数组。弹窗和抽屉状态由 `src/stores/sitePanels.ts` 管理，跨页面引用网站使用稳定 ID，从当前记录推导视图。全局监听随应用生命周期注册与释放。
- **隔离演示数据和原生调用。** 业务类型与默认配置由业务模块定义，`src/mocks/` 只提供演示数据和模拟行为。页面与组件不直接导入演示数据。按功能封装 Tauri 命令及请求、返回类型，Rust 明确返回操作结果，前端无需根据错误码推断后端执行顺序。
- **Rust 按职责划分。** `src-tauri/src/lib.rs` 负责初始化、共享状态和命令注册。`commands/` 与 `mcp/` 分别处理桌面和协议调用，两个入口共用同一套业务逻辑。检测、安装等核心模块不依赖前端、窗口或传输协议。托盘等平台交互留在原生界面模块。
- **控制依赖方向和拆分尺度。** 保持调用关系单向，避免循环导入、业务模块互相修改内部状态，以及通用组件依赖具体页面。一个文件承担多种独立职责，或修改同一规则需要同步多处时，先整理边界。按职责拆分，避免按行数机械拆文件、堆叠空壳层或预建空目录。
- **交付前检查结构。** 沿实际操作从界面或 MCP 追到核心逻辑，确认同一规则只有一处实现，替换数据来源时无需改写展示组件。检查旧路径、失效导入、无用代码和过期文档。纯重构保留现有行为、界面与交互，用相关测试和实际运行结果验证。

## 简洁表达与消除重复

让同一条业务规则只写一次。遇到几段相似的代码，先分清哪些步骤相同、哪些条件或数据在变化，再选读起来最直接的写法。简化后要能一眼看出执行顺序、结束条件和失败结果，修改规则时也应只需改一处。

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
