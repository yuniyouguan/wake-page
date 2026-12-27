import { useCopyText } from "@/composables/useCopyText";
import { siteAddress } from "@/features/sites/format";
import type { Site } from "@/features/sites/types";

/** 网站菜单和详情页复制同一份可在浏览器打开的完整地址。 */
export function useCopyAddress() {
  /** 地址复制操作的文案和反馈。 */
  const { label, copy } = useCopyText("sites.copy");

  /** 界面仅显示主机和端口，复制时补上协议。 */
  const copyAddress = (site: Site) => copy(`http://${siteAddress(site)}`);

  return { label, copy: copyAddress };
}
