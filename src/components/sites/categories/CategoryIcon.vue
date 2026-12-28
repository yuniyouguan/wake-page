<script setup lang="ts">
/** @file 分类筛选、列表及管理器统一的图标外观。 */
import { categoryColors, categoryIcons } from "@/features/categories/appearance";
import type { Category } from "@/features/categories/model";

/** 图标与颜色来自同一条分类记录。 */
defineProps<{ item: Pick<Category, "color" | "icon"> }>();
</script>

<template>
  <span class="site-icon" :style="{ '--tint': categoryColors[item.color] }" aria-hidden="true">
    <component :is="categoryIcons[item.icon]" />
  </span>
</template>

<style scoped>
.site-icon {
  width: 1.78rem;
  height: 1.78rem;
  display: inline-grid;
  place-items: center;
  border-radius: var(--compact-radius);
  flex: none;
  background: color-mix(in srgb, var(--tint) 16%, var(--card));
  color: color-mix(in srgb, var(--tint) 82%, var(--foreground));
}
.site-icon svg { width: 1.08rem; height: 1.08rem; stroke-width: 2; }
</style>
