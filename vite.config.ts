import { fileURLToPath, URL } from "node:url";
import process from "node:process";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

/** 通过远程设备调试时由 Tauri 提供开发主机地址。 */
const host = process.env.TAURI_DEV_HOST;
/** 优先用 Tauri 的构建目标，单独启动 Vite 时沿用本机平台。 */
const windows = process.env.TAURI_ENV_PLATFORM
  ? process.env.TAURI_ENV_PLATFORM === "windows"
  : process.platform === "win32";

export default defineConfig({
  plugins: [vue(), tailwindcss()],
  define: { "import.meta.env.WINDOWS": windows },
  resolve: {
    alias: {
      "@": fileURLToPath(new URL("./src", import.meta.url)),
    },
  },

  // 保留 Rust 编译输出，开发端口须与 tauri.conf.json 一致。
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  build: {
    // Reka UI 是共享的运行时原语，独立缓存后避免把主入口推过体积阈值。
    rolldownOptions: {
      output: {
        codeSplitting: {
          groups: [{
            name: "reka-ui",
            test: /node_modules[\\/]reka-ui[\\/]/,
            priority: 20,
          }],
        },
      },
    },
  },
});
