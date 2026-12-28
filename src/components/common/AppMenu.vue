<script setup lang="ts">
/** @file 公用下拉菜单，使用 Reka 处理键盘导航、焦点和窗口边缘碰撞。 */
import {
  DropdownMenuContent, DropdownMenuGroup, DropdownMenuPortal,
  DropdownMenuRoot, DropdownMenuTrigger,
} from "reka-ui";
import { ScrollArea } from "@/components/ui/scroll-area";

/** 菜单相对于触发控件的对齐位置。 */
defineProps<{ align?: "start" | "end" }>();
</script>

<template>
  <DropdownMenuRoot>
    <DropdownMenuTrigger as-child>
      <slot name="trigger" />
    </DropdownMenuTrigger>
    <DropdownMenuPortal>
      <DropdownMenuContent
        class="app-menu" :align="align ?? 'end'" :side-offset="6" :collision-padding="10"
      >
        <ScrollArea class="menu-scroll" type="auto">
          <DropdownMenuGroup>
            <slot />
          </DropdownMenuGroup>
        </ScrollArea>
      </DropdownMenuContent>
    </DropdownMenuPortal>
  </DropdownMenuRoot>
</template>

<style>
.app-menu {
  min-width: 9rem;
  --menu-inset: 4px;
  --menu-radius: calc(var(--radius) + var(--menu-inset) + 1px);
  padding: var(--menu-inset);
  border: 1px solid var(--border);
  border-radius: var(--menu-radius);
  background: var(--popover);
  color: var(--popover-foreground);
  box-shadow: var(--floating-shadow);
  font-size: .9rem;
  transform-origin: var(--reka-dropdown-menu-content-transform-origin);
}
/* 默认展示九行，分组菜单另留出分隔线的位置。扣除上下内边距和描边后再限制高度。 */
.menu-scroll {
  --menu-row-height: 34px;
  max-height: min(9 * var(--menu-row-height) + var(--separators, 0px), var(--reka-dropdown-menu-content-available-height) - 10px);
}
.menu-scroll:has([role="separator"]) { --separators: 20px; }
.menu-scroll:has([data-slot="scroll-area-scrollbar"]) [role="group"] { padding-right: 10px; }
/* 弹层翻转到按钮上方时，展开和收回方向随 Reka 的实际定位一起反转。 */
.app-menu[data-side="bottom"] { --menu-start: -5px; }
.app-menu[data-side="top"] { --menu-start: 5px; }
.app-menu[data-state="open"] { animation: menu-in var(--motion-control) var(--ease-out-soft); }
.app-menu[data-state="closed"] { animation: menu-out 120ms ease-in forwards; pointer-events: none; }
@keyframes menu-in {
  from { opacity: 0; transform: translateY(var(--menu-start)) scale(.95); }
}
@keyframes menu-out {
  to { opacity: 0; transform: translateY(var(--menu-start)) scale(.97); }
}
.app-menu [role^="menuitem"] {
  display: flex;
  align-items: center;
  min-height: var(--menu-row-height);
  gap: .6rem;
  border-radius: var(--radius);
  padding: .52rem .72rem;
  cursor: pointer;
  outline: none;
  white-space: nowrap;
}
.app-menu [data-highlighted] { background: var(--muted); }
.app-menu [data-active="true"] { color: var(--highlight); background: var(--selection); }
.app-menu [role="separator"] { height: 1px; background: var(--border); margin: .26rem 0; }
.app-menu [role="group"] > small { display: block; padding: .25rem .72rem; color: var(--muted-foreground); }
.app-menu svg { width: .98rem; height: .98rem; }
</style>
