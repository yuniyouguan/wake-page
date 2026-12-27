import { useEventListener } from "@vueuse/core";
import { nextTick, ref } from "vue";
import { useSitesStore } from "@/stores/sites";

/** 用指针事件排序，避免 Windows WebView 的文件拖放接管网页内部拖动。 */
export function useFavoriteOrder() {
  /** 收藏与最近使用分开排序。 */
  const sites = useSitesStore();
  /** 记录按下位置，短距离抖动仍视为普通点击。 */
  let press: { index: number; x: number; y: number; grid: HTMLElement } | undefined;
  /** 移动中的卡片与鼠标所在的目标格。 */
  const moving = ref(-1);
  /** 释放指针时的插入位置。 */
  const target = ref(-1);
  /** 只平移拖动项，不在移动途中反复重排。 */
  const offset = ref("");

  /** 支持鼠标拖放和键盘移动到相邻位置。 */
  function move(from: number, to: number) {
    if (from === to || to < 0 || to >= sites.favorites.length) return;
    const focused = document.querySelector<HTMLElement>('[data-order] button:focus-visible');
    const [site] = sites.favorites.splice(from, 1);
    sites.favorites.splice(to, 0, site);
    // Vue 移动了包含焦点的节点时，键盘用户仍可连续调整同一张卡片。
    if (focused) nextTick(() => focused.focus());
  }

  /** 不从收藏按钮或菜单按钮开始拖动。 */
  function begin(event: PointerEvent, index: number) {
    if (event.button !== 0 || (event.target as Element).closest('[data-slot="button"]')) return;
    const grid = (event.currentTarget as HTMLElement).parentElement!;
    press = { index, grid, x: event.clientX, y: event.clientY };
  }

  useEventListener("pointermove", event => {
    if (!press) return;
    const dx = event.clientX - press.x;
    const dy = event.clientY - press.y;
    if (moving.value === -1) {
      if (Math.hypot(dx, dy) < 5) return;
      // 让网格接收释放事件，拖放结束不会意外启动网站。
      press.grid.setPointerCapture(event.pointerId);
      moving.value = press.index;
    }
    offset.value = `${dx}px ${dy}px`;
    const item = document.elementFromPoint(event.clientX, event.clientY)?.closest("[data-order]");
    target.value = item ? Number(item.getAttribute("data-order")) : -1;
  });

  /** 失焦或手势中断时取消当前移动。 */
  function cancel() {
    press = undefined;
    moving.value = target.value = -1;
    offset.value = "";
  }

  useEventListener("pointerup", () => {
    if (moving.value !== -1) move(moving.value, target.value);
    cancel();
  });
  useEventListener(window, ["pointercancel", "blur"], cancel);

  return { moving, target, offset, begin, move };
}
