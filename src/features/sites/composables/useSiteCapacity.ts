import { ref, type TemplateRef, watchPostEffect } from "vue";

/** 根据网站区域的剩余空间决定可见行数，给分页或运行列表留出实际所需的高度。 */
export function useSiteCapacity(
  area: TemplateRef<HTMLElement>,
  entries: TemplateRef<HTMLElement>,
  tail: TemplateRef<HTMLElement>,
) {
  /** 首次测量前只渲染一个样本，保证分页始终有有效的除数。 */
  const capacity = ref(1);

  watchPostEffect(onCleanup => {
    const region = area.value;
    const items = entries.value;
    const below = tail.value;
    if (!region || !items || !below) return;
    const viewport = region.closest<HTMLElement>('[data-slot="scroll-area-viewport"]')!;

    /** 只调整预览图的可见高度，保持站名、状态栏和操作尺寸不变。 */
    const measure = () => {
      const first = items.querySelector<HTMLElement>("[data-site-entry]");
      if (!first) return;

      const styles = getComputedStyle(items);
      const columns = Number(styles.getPropertyValue("--site-columns"));
      const gap = parseFloat(styles.rowGap);
      // 用滚动区内的布局尺寸，避免滚动偏移和弹窗背后的视觉缩放影响行数。
      const header = items.querySelector<HTMLElement>("[data-site-heading]");
      const available = viewport.clientHeight - region.offsetTop - below.offsetHeight - (header?.offsetHeight ?? 0);
      const image = first.querySelector<HTMLElement>("[data-site-thumbnail]");
      const fixed = first.offsetHeight - (image?.offsetHeight ?? 0);
      // 快照最多裁到 2:1。空间更紧时减少一行，列表模式则只计算行高。
      const minimum = image ? image.offsetWidth / 2 : 0;
      const rows = Math.max(1, Math.floor((available + gap) / (fixed + minimum + gap)));
      capacity.value = columns * rows;
      if (image) {
        const limit = (available + gap) / rows - gap - fixed;
        items.style.setProperty("--preview-limit", Math.max(minimum, limit) + "px");
      }
    };

    // 只观察可用空间和尾部高度，网格自身增减行不触发新一轮测量。
    let frame = 0;
    const observer = new ResizeObserver(() => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(measure);
    });
    observer.observe(viewport);
    observer.observe(below);
    measure();
    onCleanup(() => {
      observer.disconnect();
      cancelAnimationFrame(frame);
    });
  });

  return capacity;
}
