import { invoke, isTauri } from "@tauri-apps/api/core";
import { ref, watch, type Ref } from "vue";
import { useI18n } from "vue-i18n";

/** 后端确认的静态网站。 */
interface Project {
  /** 主页所在目录。 */
  root: string;
  /** 标题或目录名，仅用作建议。 */
  name: string;
}

/** 添加与重新识别共用原生检测、路径规范化和错误反馈。 */
export function useProjectInspection(folder: Ref<string>) {
  /** 浏览器只保留演示流程。 */
  const desktop = isTauri();
  /** 路径错误由当前语言包说明。 */
  const { t, te } = useI18n();
  /** 已检查的文件夹，输入改变后立即失效。 */
  const project = ref<Project>();
  /** 文件选择或检测期间锁定本次路径，避免重复提交。 */
  const checking = ref(false);
  /** 可直接显示的错误提示。 */
  const error = ref("");

  watch(folder, () => {
    project.value = undefined;
    error.value = "";
  }, { flush: "sync" });

  /** 选取文件或检测当前路径，取消选择时保留上一次结果。 */
  async function inspect(browse = false) {
    if (checking.value) return;
    checking.value = true;
    try {
      if (browse) {
        const file = await invoke<string | null>("choose_index");
        if (!file) return;
        folder.value = file;
      }
      const site = await invoke<Project>("inspect_project", { path: folder.value.trim() });
      folder.value = site.root;
      project.value = site;
      error.value = "";
      return site;
    } catch (cause) {
      project.value = undefined;
      const code = (cause as { code?: string })?.code;
      error.value = t(code && te("inspection.errors." + code) ? "inspection.errors." + code : "inspection.errors.UNKNOWN");
    } finally {
      checking.value = false;
    }
  }

  return { desktop, project, checking, error, inspect };
}
