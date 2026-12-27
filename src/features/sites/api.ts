import { invoke } from "@tauri-apps/api/core";

/** 后端确认的静态网站。 */
export interface Project {
  /** 主页所在目录。 */
  root: string;
  /** 标题或目录名，仅用作建议。 */
  name: string;
}

/** 打开本机文件选择器，取消时返回空值，保留原先输入。 */
export function chooseIndex() {
  return invoke<string | null>("choose_index");
}

/** 只读检测本机静态入口，路径规范化和标题提取统一由 Rust 完成。 */
export function inspectProject(path: string) {
  return invoke<Project>("inspect_project", { path });
}
