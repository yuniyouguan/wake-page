import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

/** 浏览器预览沿用相同的界面，不会请求桌面端独有的能力。 */
export const desktop = isTauri();

/** 自绘标题栏和系统托盘共用当前原生窗口。 */
export const appWindow = desktop ? getCurrentWindow() : null;
