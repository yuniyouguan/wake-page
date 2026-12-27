import { useTimeoutFn } from "@vueuse/core";
import { ref } from "vue";
import { siteAddress, type Site } from "@/stores/sites";

/** 仅在用户点击时复制显示的地址，保留失败提示以便改为手动复制。 */
export function useCopyAddress() {
  /** 按钮与菜单在原处显示复制结果。 */
  const label = ref("sites.copy");
  /** 连续操作从最后一次反馈重新计时。 */
  const { start } = useTimeoutFn(() => { label.value = "sites.copy"; }, 1600, { immediate: false });

  /** 等系统剪贴板确认成功再更改文案。 */
  async function copy(site: Site) {
    try {
      await navigator.clipboard.writeText(`http://${siteAddress(site)}`);
      label.value = "sites.copied";
    } catch {
      label.value = "sites.copyFailed";
    }
    start();
  }

  return { label, copy };
}
