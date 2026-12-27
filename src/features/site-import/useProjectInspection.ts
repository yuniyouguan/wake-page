import { ref, watch, type Ref } from "vue";
import { explain } from "@/lib/issues";
import { invoke } from "@tauri-apps/api/core";
import type { SiteConfig } from "@/features/sites/types";

/** 检测结果不含登记后的端口、收藏与运行状态。 */
export type Project = Pick<SiteConfig, "name" | "entry" | "scope" | "driver"> & {
  /** 规范化的项目目录，不能用于替换用户最初选择的路径。 */
  root: string;
  /** 项目配置文件建议的分类。 */
  category: string | null;
};

/** 新建和重新定位共用选择、检查及错误处理。 */
export function useProjectInspection(path: Ref<string>) {
  /** 手动修改路径后立即作废之前的识别结果。 */
  const project = ref<Project>();
  /** 选择文件与读取期间避免重复提交。 */
  const checking = ref(false);
  /** 识别与保存错误显示在原位。 */
  const error = ref("");

  watch(path, () => {
    project.value = undefined;
    error.value = "";
  }, { flush: "sync" });

  /** 只有明确选择文件夹才允许托管其静态资源。 */
  async function inspect(kind?: Project["scope"]) {
    if (checking.value) return;
    checking.value = true;
    try {
      if (kind) {
        const selected = await invoke<string | null>("choose_project", { scope: kind });
        if (!selected) return;
        path.value = selected;
      }
      project.value = await invoke<Project>("inspect_project", { path: path.value });
      error.value = "";
    } catch (cause) {
      project.value = undefined;
      error.value = explain(cause);
    } finally {
      checking.value = false;
    }
  }

  return { project, checking, error, inspect };
}
