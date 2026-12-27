<script setup lang="ts">
/** @file 快速启动卡、网站网格和两种列表共用同一套网站操作。 */
import { ArrowUpRight, Clock3, ExternalLink, Play, Square, Star } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { useRuntimeStore } from "@/features/runtime/store";
import { starting } from "@/features/runtime/types";
import SiteCover from "@/features/sites/components/SiteCover.vue";
import CategoryIcon from "@/features/categories/CategoryIcon.vue";
import SiteMenu from "@/features/sites/components/SiteMenu.vue";
import SiteStatus from "@/features/runtime/SiteStatus.vue";
import { siteAddress } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 工作台突出一键启动和运行时长，管理页突出配置与最近使用。 */
const props = defineProps<{
  /** 当前网站数据。 */
  site: Site;
  /** 快速启动、网站网格、管理列表或运行列表。 */
  view: "recent" | "grid" | "list" | "running";
  /** 列表中使用页面共享的时钟。 */
  now?: number;
}>();

/** 运行状态和相对时间使用当前语言。 */
const { t, locale } = useI18n();
/** 两页共用的打开、管理和收藏操作。 */
const sites = useSitesStore();
/** 运行请求与弹层互不依赖。 */
const runtime = useRuntimeStore();
/** 统一处理站点预览与详情入口。 */
const panels = useSitePanelsStore();
/** 列表行不参与卡片预览缩放。 */
const row = computed(() => props.view === "list" || props.view === "running");
/** 缩略图、站名和操作提示共用当前语言下的名称。 */
const name = computed(() => props.site.name);
/** 启动与打开在缩略图和操作栏使用同一文案。 */
const launchLabel = computed(() => t(props.site.url ? "sites.open" : "sites.launch"));
/** 收藏状态随菜单、抽屉和快捷按钮同步。 */
const favorite = computed(() => sites.isFavorite(props.site.id));
/** 按钮提示与无障碍名称始终一致。 */
const favoriteLabel = computed(() => t(favorite.value ? "sites.unfavorite" : "sites.favorite"));
/** 时长不受时区和跨天影响。 */
const duration = computed(() => {
  const elapsed = Math.max(0, Math.floor((props.now! - props.site.startedAt!) / 1000));
  return [Math.floor(elapsed / 3600), Math.floor(elapsed / 60) % 60, elapsed % 60]
    .map(part => String(part).padStart(2, "0")).join(":");
});
/** 按分钟、小时或天显示最近使用时间，悬停可查看具体时间。 */
const lastUsed = computed(() => {
  if (!props.site.lastUsed) return t("sites.never");
  const minutes = Math.floor((props.now! - props.site.lastUsed) / 60000);
  if (minutes < 1) return t("sites.justNow");
  const format = new Intl.RelativeTimeFormat(locale.value, { numeric: "auto", style: "short" });
  if (minutes < 60) return format.format(-minutes, "minute");
  if (minutes < 1440) return format.format(-Math.floor(minutes / 60), "hour");
  return format.format(-Math.floor(minutes / 1440), "day");
});
</script>

<template>
  <article class="site-entry" :class="{ surface: !row }" :data-view="row ? 'list' : view">
    <button
      v-if="!row" class="thumbnail" :disabled="runtime.busy(site)"
      :aria-label="launchLabel + ' · ' + name"
      @click="runtime.control(site.id, 'open')"
    >
      <SiteCover :site="site" />
      <span v-if="view === 'recent'" class="open-arrow"><ArrowUpRight /></span>
    </button>
    <div class="entry-info" :class="{ 'library-row': view === 'list', 'running-row': view === 'running' }">
      <div class="identity">
        <CategoryIcon :item="sites.category(site.category)" />
        <button
          class="entry-name truncate" :disabled="view === 'recent' && runtime.busy(site)"
          :title="view === 'recent' ? name : t('sites.details') + ' · ' + name"
          @click="view === 'recent' ? runtime.control(site.id, 'open') : panels.details(site.id)"
        >
          {{ name }}
        </button>
      </div>
      <template v-if="view !== 'recent'">
        <span v-if="view === 'list'" class="entry-type">HTML</span>
        <SiteStatus :status="site.status" />
        <span class="entry-address" :title="siteAddress(site)">
          <template v-if="view === 'list'">{{ site.port }}</template>
          <template v-else-if="site.url"><span>localhost:</span>{{ site.port }}</template>
        </span>
        <span v-if="view === 'running'" class="duration" :title="t('home.uptime')"><Clock3 /> {{ duration }}</span>
        <span v-if="view === 'list'" class="last-used truncate" :title="site.lastUsed ? new Date(site.lastUsed).toLocaleString(locale) : undefined">
          {{ lastUsed }}
        </span>
      </template>
      <div class="entry-actions">
        <Button
          v-if="view === 'recent'" variant="ghost" size="icon" class="favorite"
          :aria-pressed="favorite" :title="favoriteLabel"
          :aria-label="favoriteLabel + ' · ' + name"
          @click="sites.toggleFavorite(site.id)"
        >
          <Star :fill="favorite ? 'currentColor' : 'none'" />
        </Button>
        <button v-else-if="starting(site.status)" class="text-action stop" @click="runtime.control(site.id, 'stop')">
          <Square /> {{ t("dialogs.cancel") }}
        </button>
        <button v-else class="text-action launch" :disabled="runtime.busy(site)" @click="runtime.control(site.id, 'open')">
          <ExternalLink v-if="site.url" /><Play v-else />
          {{ launchLabel }}
        </button>
        <button v-if="row && site.url" class="text-action stop" @click="runtime.control(site.id, 'stop')">
          <Square /> {{ t("sites.stop") }}
        </button>
        <SiteMenu :site="site" />
      </div>
    </div>
  </article>
</template>

<style scoped>
.site-entry { min-width: 0; }
.site-entry button:disabled { cursor: default; }
.site-entry:not([data-view="list"]) { container-type: inline-size; padding: 4px 4px 0; }
.thumbnail {
  display: grid;
  place-items: center;
  width: 100%;
  position: relative;
  overflow: hidden;
  aspect-ratio: 960 / 578;
  max-height: var(--preview-limit);
  border-radius: calc(var(--panel-radius) - 4px);
  background-color: var(--muted);
}
.thumbnail:focus-visible { outline-offset: -3px; }
.thumbnail :deep(img) {
  position: absolute;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center top;
  transform-origin: right top;
  transition: transform var(--motion-panel) var(--ease-out-soft);
}
.thumbnail:not(:disabled):hover :deep(img) { transform: scale(1.018); }
.thumbnail:active :deep(img) { transform: scale(1); transition-duration: var(--motion-press); }
.thumbnail :deep(.no-snapshot) { width: 2.5rem; height: 2.5rem; color: var(--muted-foreground); }
.open-arrow {
  display: grid;
  place-items: center;
  width: clamp(24px, 8.5%, 2.05rem);
  aspect-ratio: 1;
  position: absolute;
  right: 2%;
  top: 2.5%;
  border-radius: 50%;
  background: #fff;
  color: #12192a;
  box-shadow: 0 .1rem .48rem #17203926;
  transition: translate var(--motion-control) var(--ease-out-soft), scale var(--motion-control) var(--ease-rebound);
}
.thumbnail:hover .open-arrow { translate: 1px -1px; }
.thumbnail:active .open-arrow { scale: .9; transition-duration: var(--motion-press); }
.open-arrow svg { width: 66%; height: 66%; }
.entry-info {
  display: grid;
  align-items: center;
  padding: 0 4px 0 8px;
  min-height: 44px;
  column-gap: 8px;
}
.identity, .entry-actions, .duration { display: flex; align-items: center; min-width: 0; }
.identity { gap: 8px; }
.entry-actions { justify-content: flex-end; }
.entry-name { text-align: left; font-weight: 580; letter-spacing: -.01em; }
.entry-name:hover { color: var(--highlight); }
.launch svg, .stop svg { transition: scale var(--motion-control) var(--ease-rebound); }
.launch:hover svg, .stop:hover svg { scale: 1.08; }
.stop:hover { color: var(--destructive); }
.entry-address, .duration, .last-used, .entry-type { color: var(--muted-foreground); white-space: nowrap; }
.entry-address, .duration { user-select: text; font-variant-numeric: tabular-nums; }
.duration { gap: 6px; }
.duration svg { width: .97rem; height: .97rem; }
.entry-info :deep([data-slot="button"]) { color: var(--muted-foreground); }
.entry-info :deep([data-slot="button"] svg) { width: 1.16rem; height: 1.16rem; }
[data-view="recent"] .entry-info { grid-template-columns: minmax(0, 1fr) auto; }
.favorite[aria-pressed="true"] { color: #e7a129; }
.favorite[aria-pressed="false"]:not(:focus-visible) { opacity: 0; }
.site-entry:hover .favorite[aria-pressed="false"] { opacity: 1; }
.favorite[aria-pressed="true"] svg { animation: mark-favorite var(--motion-control) var(--ease-rebound); }
@keyframes mark-favorite { from { transform: scale(.74) rotate(-14deg); } }
[data-view="grid"] .entry-info {
  grid-template-columns: auto auto minmax(0, 1fr) auto;
  grid-template-rows: 20px 16px;
  align-content: center;
  min-height: 56px;
}
[data-view="grid"] .identity { display: contents; }
[data-view="grid"] .site-icon { grid-area: 1 / 1 / 3 / 2; }
[data-view="grid"] .entry-actions { grid-area: 1 / 4 / 3 / 5; gap: 4px; }
[data-view="grid"] .entry-name { grid-column: 2 / 4; grid-row: 1; }
[data-view="grid"] .entry-status, [data-view="grid"] .entry-address {
  grid-row: 2;
  font-size: .82rem;
}
[data-view="grid"] .entry-status { grid-column: 2; gap: 4px; }
[data-view="grid"] .entry-address { grid-column: 3; }
[data-view="grid"] .launch { font-size: .89rem; }
.running-row { grid-template-columns: 1.3fr .65fr 1.2fr 1fr auto; }
[data-view="list"] .entry-info {
  padding-inline: 0;
  min-height: 48px;
  font-size: .92rem;
}
[data-view="list"] .entry-actions { gap: 12px; }
[data-view="list"] + [data-view="list"] { box-shadow: inset 0 1px var(--border); }
[data-view="list"] .entry-name { font-size: .97rem; }
[data-view="list"] .text-action { font-size: .9rem; min-width: 4.8rem; }
/* 矮窗口下适当收紧列表行距。 */
@media (max-height: 840px) {
  [data-view="list"] .library-row { min-height: 44px; }
}
/* 窄卡片优先保留名称、端口和常用操作。 */
@container (max-width: 21rem) {
  [data-view="recent"] .entry-info { min-height: 40px; }
  [data-view="grid"] .entry-info { min-height: 52px; padding-inline: 4px 0; column-gap: 4px; }
  [data-view="grid"] .site-icon { margin-right: 4px; }
  .launch { padding-inline: .2rem; }
}
@container (max-width: 20.5rem) {
  [data-view="grid"] .entry-address span { display: none; }
}
@media (max-width: 900px) {
  .running-row { grid-template-columns: minmax(0, 1fr) 5.2rem 7.4rem 6.2rem auto; }
  [data-view="list"] .entry-actions { gap: 4px; }
  [data-view="list"] .text-action { min-width: 4rem; padding-inline: 4px; }
  [data-view="list"] .entry-status { gap: 4px; }
  [data-view="recent"] .entry-name { font-size: .95rem; }
  [data-view="recent"] .entry-info { gap: 4px; padding-inline: 4px 0; }
  [data-view="recent"] .identity { gap: 4px; }
}
@media (max-width: 700px) {
  .running-row { grid-template-columns: minmax(0, 1fr) 5rem 7rem 5.5rem auto; }
  [data-view="list"] .entry-name { font-size: .94rem; }
  .duration { gap: 3px; }
}
@media (max-width: 579px) {
  .running-row { grid-template-columns: minmax(0, 1fr) 6rem auto; }
  .running-row .entry-status, .running-row .entry-address, [data-view="list"] .stop { display: none; }
}
</style>
