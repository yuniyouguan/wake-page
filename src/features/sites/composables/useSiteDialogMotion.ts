import { ref, watch } from "vue";
import { type DialogEntry, useSitePanelsStore } from "@/stores/sitePanels";

/** 切页时只定位可交互页面的入口，快捷键与托盘沿用相同的动效起点。 */
function dialogTrigger(entry: DialogEntry) {
  return document.querySelector<HTMLElement>(`[data-dialog-trigger="${entry}"]:not([inert] *)`);
}

/** 用按钮的实际中心和外形定位弹窗。退场时还原内容区的缩放，落点与按钮复位后重合。 */
function measureEntry(panel: HTMLElement, entry: DialogEntry) {
  const button = dialogTrigger(entry);
  if (!button) return;
  const rect = button.getBoundingClientRect();
  const page = button.closest<HTMLElement>(".page-scroll");
  const bounds = page?.getBoundingClientRect();
  const scale = page && bounds ? bounds.width / page.offsetWidth : 1;
  const x = (rect.left + rect.width / 2 - (bounds?.left ?? 0)) / scale;
  const y = (rect.top + rect.height / 2 - (bounds?.top ?? 0)) / scale + (page?.offsetTop ?? 0);
  const style = getComputedStyle(button);
  panel.style.setProperty("--entry-offset", `translate(${x - window.innerWidth / 2}px, ${y - window.innerHeight / 2}px)`);
  panel.style.setProperty("--entry-width", style.width);
  panel.style.setProperty("--entry-height", style.height);
  panel.style.setProperty("--entry-radius", style.borderTopLeftRadius);
  panel.style.setProperty("--entry-fill", style.backgroundColor);
}

/** 以居中的预览面板为基准，等比缩放到卡片宽度，避免拉伸站点快照。 */
function cardTransform(rect: DOMRect, panel: HTMLElement) {
  const x = rect.left + rect.width / 2 - window.innerWidth / 2;
  const y = rect.top + rect.height / 2 - window.innerHeight / 2;
  return `translate(${x}px, ${y}px) scale(${rect.width / panel.offsetWidth})`;
}

/** 搜索与添加直接聚焦输入框，预览与完成提示聚焦关闭按钮。 */
function focusControl(panel: HTMLElement) {
  panel.querySelector<HTMLElement>("input, button")?.focus({ preventScroll: true });
}

/** 弹窗和抽屉关闭时优先回到入口。入口已被移除时，回到当前页面选中的筛选项。 */
export function siteFocusTarget(trigger: HTMLElement | null) {
  return trigger?.isConnected ? trigger
    : document.querySelector<HTMLElement>('.page-scroll:not([inert]) .filters [aria-checked="true"]');
}

/** 管理网站弹窗的来源、原位切换和焦点，DOM 引用只在本次弹窗期间有效。 */
export function useSiteDialogMotion() {
  /** 预览、搜索和添加共用同一个弹层。 */
  const panels = useSitePanelsStore();
  /** 动画入口独立于键盘焦点，Ctrl+K 也从标题栏放大镜展开。 */
  const entry = ref<DialogEntry>();
  /** Reka 挂载后提供的实际面板。 */
  let panel: HTMLElement | null = null;
  /** 触发预览的控件。菜单项随菜单销毁，需保留卡片上的更多按钮。 */
  let trigger: HTMLElement | null = null;
  /** 列表行没有缩略图，不将整行拉伸成预览。 */
  let card: HTMLElement | null = null;
  /** 启动网站会改变最近使用的排序，入场只使用重排前的位置。 */
  let origin: DOMRect | undefined;
  /** 原位切换前的尺寸，只用于底板的变形。 */
  let previousSize: DOMRect | undefined;

  /** 首次绘制前定位入口按钮或来源卡片，同时把焦点交给弹窗内的控件。 */
  function onOpen(event: Event) {
    event.preventDefault();
    panel = event.target as HTMLElement;
    if (entry.value) measureEntry(panel, entry.value);
    if (origin) panel.style.setProperty("--panel-from", cardTransform(origin, panel));
    focusControl(panel);
  }

  /** 从菜单打开时恢复到更多按钮。筛选移除了当前网站时，回到选中的筛选项。 */
  function onClose(event: Event) {
    const target = trigger && siteFocusTarget(trigger);
    if (target) {
      event.preventDefault();
      target.focus({ preventScroll: true });
    }
    trigger = card = panel = null;
    origin = undefined;
    entry.value = undefined;
  }

  watch(() => panels.dialog, (next, previous) => {
    if (!previous && (next === "add" || next === "search")) entry.value = next;
    if (!panel) {
      // 在另一弹窗退场时按 Ctrl+K，原焦点即将卸载，搜索关闭后回到放大镜。
      if (next === "search" && document.activeElement?.closest('[role="dialog"]')) {
        trigger = dialogTrigger("search");
      } else if (next && typeof next === "object") {
        trigger = document.querySelector<HTMLElement>('.site-entry button:is(:focus, [aria-expanded="true"])');
        card = trigger?.closest<HTMLElement>('.site-entry:not([data-view="list"])') ?? null;
        origin = card?.getBoundingClientRect();
      }
      return;
    }

    if (next && previous) {
      previousSize = panel.getBoundingClientRect();
      return;
    }

    // 中途关闭或重新打开时，从当前帧折返，遮罩亮度也随之衔接。
    const current = getComputedStyle(panel);
    panel.style.setProperty("--panel-from", current.transform);
    panel.style.setProperty("--panel-opacity", current.opacity);
    if (entry.value) {
      panel.style.setProperty("--fold-from", current.getPropertyValue("--dialog-fold"));
      measureEntry(panel, entry.value);
    }
    const shade = document.querySelector<HTMLElement>(".modal-shade");
    if (shade) shade.style.setProperty("--shade-from", getComputedStyle(shade).opacity);

    if (!next) {
      // 启动后卡片可能换位、被筛选掉或已滚出视口。
      const rect = card?.getBoundingClientRect();
      const viewport = card?.closest(".page-scroll")?.getBoundingClientRect();
      if (rect && viewport && rect.top < viewport.bottom && rect.bottom > viewport.top) {
        panel.style.setProperty("--panel-to", cardTransform(rect, panel));
      }
      return;
    }

    // 退场中按 Ctrl+K 会复用尚未卸载的面板，搜索不沿用上次预览的收回位置。
    card = null;
    panel.style.removeProperty("--panel-to");
    delete panel.dataset.swapped;
  }, { flush: "sync" });

  // 等 Vue 替换内容后再测量和聚焦，包括复用面板、不会再次触发自动聚焦的情况。
  watch(() => panels.dialog, next => {
    if (!next || !panel) return;
    if (previousSize) {
      const x = previousSize.width / panel.offsetWidth;
      const y = previousSize.height / panel.offsetHeight;
      panel.style.setProperty("--surface-from", `scale(${x}, ${y})`);
      panel.dataset.swapped = "";
      previousSize = undefined;
    }
    focusControl(panel);
  }, { flush: "post" });

  return { entry, onOpen, onClose };
}
