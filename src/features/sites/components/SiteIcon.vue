<script setup lang="ts">
/** @file 同一个网站在卡片、列表和搜索结果中使用同一枚图标。 */
import {
  BookOpen, CalendarDays, CloudSun, CookingPot, Disc3, Globe, Image, Images, Leaf, MountainSnow,
  Palette, StickyNote, Timer, type LucideIcon,
} from "@lucide/vue";

/** 网站的稳定标识，手动添加的站点使用通用图标。 */
defineProps<{ id: string }>();

/** 与静态网页内容匹配的示例图标。 */
const icons: Record<string, LucideIcon> = {
  alps: MountainSnow,
  ledger: Leaf,
  moodboard: Image,
  compress: Images,
  focus: Timer,
  books: BookOpen,
  weather: CloudSun,
  notes: StickyNote,
  music: Disc3,
  planner: CalendarDays,
  palette: Palette,
  recipes: CookingPot,
};
</script>

<template>
  <span class="site-icon" :data-site="id" aria-hidden="true">
    <component :is="icons[id] ?? Globe" />
  </span>
</template>

<style scoped>
.site-icon {
  width: 1.78rem;
  height: 1.78rem;
  display: grid;
  place-items: center;
  border-radius: .52rem;
  flex: none;
  background: var(--muted);
  color: var(--highlight);
}
.site-icon svg { width: 1.08rem; height: 1.08rem; stroke-width: 2; }
[data-site="alps"], [data-site="weather"] { color: #3261f2; background: #d9e5ff; }
[data-site="ledger"] { color: #13794c; background: #cdf6e5; }
[data-site="moodboard"], [data-site="recipes"] { color: white; background: #ff6929; }
[data-site="compress"], [data-site="music"] { color: white; background: #7973ff; }
[data-site="focus"], [data-site="planner"] { color: white; background: #fa6468; }
[data-site="books"], [data-site="notes"] { color: white; background: #dc9e2e; }
[data-site="palette"] { color: white; background: #168d98; }
</style>
