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

## Development and Build Commands

Run commands from the repository root.

| Command | Purpose |
| --- | --- |
| `pnpm install` | Install frontend dependencies from `pnpm-lock.yaml`. |
| `pnpm dev` | Start Vite at `http://localhost:1420` for browser-only UI work. |
| `pnpm tauri dev` | Start Vite and the desktop app together. Leave port 1420 free. |
| `pnpm build` | Run `vue-tsc --noEmit` and build the frontend into `dist/`. |
| `pnpm preview` | Serve the built frontend locally. |
| `pnpm tauri build` | Build the frontend and package the desktop app. |

## Coding Style and Naming

Vue files use `<script setup lang="ts">`, two-space indentation, PascalCase component names, and camelCase functions. TypeScript runs in strict mode. No frontend lint or formatting script is configured.

Rust uses four-space indentation and snake_case functions. Check formatting with `cargo fmt --manifest-path src-tauri/Cargo.toml --check`.

## Testing

No frontend test runner or coverage threshold is configured. Run `pnpm build` for frontend changes. For localization, switch languages in `pnpm tauri dev` and verify the selection survives a restart.

Place Rust unit tests beside the implementation in a `#[cfg(test)]` module. Name tests after the behavior they verify. Run `cargo test --manifest-path src-tauri/Cargo.toml`.

## Commits and Pull Requests

Use a descriptive commit subject such as `Bundle Geist for offline use`. In pull requests, describe the change and verification steps. Link related issues and include screenshots for visible UI changes.
