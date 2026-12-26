<script setup lang="ts">
/** @file 分段选择器的滑动底色。实际的导航和单选控件继续负责点击、焦点和键盘操作。 */
import { onMounted, onUnmounted, useTemplateRef, watch } from "vue";

/** 仅在选项变化时播放滑动，语言和窗口尺寸变化时直接对齐。 */
const props = defineProps<{
  /** 当前路由或单选组的选中值。 */
  value: string;
}>();
/** 不占布局空间的选中底色。 */
const pill = useTemplateRef<HTMLSpanElement>("pill");
/** 文字长度、数字位数和窗口宽度都可能改变选项的位置。 */
let observer: ResizeObserver;

/** 用屏幕上的当前位置作为起点，快速反向切换时无需等上一次动画结束。 */
function align(animate = false) {
  const marker = pill.value!;
  const group = marker.parentElement!;
  const selected = group.querySelector<HTMLElement>('[aria-checked="true"], [aria-current="page"]');
  if (!selected) return;

  const previous = marker.getBoundingClientRect();
  const target = selected.getBoundingClientRect();
  const track = group.getBoundingClientRect();
  marker.style.left = `${target.left - track.left}px`;
  marker.style.width = `${target.width}px`;
  if (!animate || !previous.width) return;

  const distance = previous.left + previous.width / 2 - target.left - target.width / 2;
  const ratio = previous.width / target.width;
  // 位置先行，移到中段时稍稍拉长，到位后只回弹一次。
  marker.animate([
    { transform: `translateX(${distance}px) scale(${ratio}, .92)` },
    { transform: `translateX(${distance * .3}px) scale(1.08, .94)`, offset: .7 },
    { transform: `translateX(${-Math.sign(distance)}px) scale(.98, 1.05)`, offset: .94 },
    { transform: "none" },
  ], { duration: 260, easing: "cubic-bezier(.24, .72, .28, 1)" });
}

onMounted(() => {
  align();
  observer = new ResizeObserver(() => align());
  const group = pill.value!.parentElement!;
  // 窄屏下只会缩小按钮内边距，需观察包含内边距的实际宽度。
  for (const item of group.querySelectorAll("a, button")) observer.observe(item, { box: "border-box" });
});
onUnmounted(() => observer.disconnect());
watch(() => props.value, () => align(true), { flush: "post" });
</script>

<template>
  <span ref="pill" class="selection-pill" aria-hidden="true" />
</template>

<style scoped>
.selection-pill {
  position: absolute;
  inset-block: var(--pill-inset, 0px);
  z-index: -1;
  pointer-events: none;
  border-radius: inherit;
  background: var(--pill-color, var(--primary));
  transition: scale var(--motion-control) var(--ease-rebound);
}
.segments:has(> :active) .selection-pill {
  scale: 1.06 .9;
  transition-duration: var(--motion-press);
}
</style>
