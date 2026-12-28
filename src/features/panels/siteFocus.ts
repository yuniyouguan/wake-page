/** 站点菜单从弹出层进入预览或详情时，将焦点归还到对应站点的入口。 */
export function activeSiteTrigger() {
  return document.querySelector<HTMLElement>('[data-site-entry] button:is(:focus, [aria-expanded="true"])');
}

/** 弹窗和抽屉关闭时优先回到入口。入口已被移除时，回到当前页面选中的筛选项。 */
export function siteFocusTarget(trigger: HTMLElement | null) {
  return trigger?.isConnected ? trigger
    : document.querySelector<HTMLElement>('.page-scroll:not([inert]) [data-site-filter] [aria-checked="true"]');
}
