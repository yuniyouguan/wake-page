import { useTimeoutFn } from "@vueuse/core";
import { ref } from "vue";
import { useDesktopStore } from "@/stores/desktop";

/** 复制指定文本并短暂反馈结果，随后恢复调用方的操作提示。 */
export function useCopyText(action: string) {
  /** 剪贴板写入由桌面 Store 处理，按钮之间不共享提示。 */
  const shell = useDesktopStore();
  /** 按钮与菜单在原处显示复制结果。 */
  const label = ref(action);
  /** 连续操作从最后一次反馈重新计时。 */
  const { start } = useTimeoutFn(() => { label.value = action; }, 1600, { immediate: false });

  /** 等系统剪贴板确认成功再更改文案。 */
  async function copy(text: string) {
    try {
      await shell.copyText(text);
      label.value = "sites.copied";
    } catch {
      label.value = "sites.copyFailed";
    }
    start();
  }

  return { label, copy };
}
