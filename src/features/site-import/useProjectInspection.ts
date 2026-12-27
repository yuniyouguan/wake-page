import { ref, watch, type Ref } from "vue";
import { useSitesStore } from "@/features/sites/store";
import type { Project } from "@/features/sites/types";
import { explain } from "@/lib/issues";

/** 新建和重新定位共用选择、检查及错误处理。 */
export function useProjectInspection(path: Ref<string>) {
  /** 外部读写交给网站 Store，检测结果只属于当前表单。 */
  const sites = useSitesStore();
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
        const selected = await sites.chooseProject(kind);
        if (!selected) return;
        path.value = selected;
      }
      project.value = await sites.inspectProject(path.value);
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
