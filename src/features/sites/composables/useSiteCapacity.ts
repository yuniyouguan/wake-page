import { ref, type TemplateRef, watchPostEffect } from "vue";

/** 先按最小行高排满，再均分余量。末页也按整页行数分配空间。 */
export function fitSiteRows(available: number, minimum: number, gap = 0) {
  const rows = Math.max(1, Math.floor((available + gap) / (minimum + gap)));
  const height = Math.max(minimum, (available + gap) / rows - gap);
  return { rows, height };
}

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

    const header = items.querySelector<HTMLElement>("[data-site-heading]");
    const measure = () => {
      // 用滚动区内的布局尺寸，避免滚动偏移和弹窗背后的视觉缩放影响行数。
      const available = viewport.clientHeight - region.offsetTop - below.offsetHeight;
      if (header) {
        const { rows, height } = fitSiteRows(available - header.offsetHeight, 44);
        items.style.setProperty("--site-row-height", Math.min(48, height) + "px");
        capacity.value = rows;
        return;
      }

      const first = items.querySelector<HTMLElement>("[data-site-entry]");
      const image = first?.querySelector<HTMLElement>("[data-site-thumbnail]");
      if (!first || !image) return;

      const styles = getComputedStyle(items);
      const columns = Number(styles.getPropertyValue("--site-columns"));
      const fixed = first.offsetHeight - image.offsetHeight;
      // 网站库按 176px 整行计算，拉宽只改变预览裁切。工作台保留 2:1 的预览下限。
      const minimum = first.dataset.view === "recent" ? fixed + image.offsetWidth / 2 : 176;
      const { rows, height } = fitSiteRows(available, minimum, parseFloat(styles.rowGap));
      items.style.setProperty("--preview-limit", `${height - fixed}px`);
      capacity.value = columns * rows;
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
