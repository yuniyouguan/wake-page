<script setup lang="ts">
/** @file 网站入口。根据所在场景切换为最近使用卡片、带状态的网格或紧凑列表行。 */
import { ArrowUpRight, ExternalLink, PanelsTopLeft, Play, Square } from "@lucide/vue";
import { useI18n } from "vue-i18n";
import SiteIcon from "@/components/SiteIcon.vue";
import SiteMenu from "@/components/SiteMenu.vue";
import { type Site, siteName, useSitesStore } from "@/stores/sites";

/** 网站及其呈现方式。 */
defineProps<{
  /** 当前网站数据。 */
  site: Site;
  /** 最近使用区隐藏状态栏，列表则以地址和操作替代缩略图。 */
  view: "recent" | "grid" | "list";
}>();

/** 运行状态和按钮提示。 */
const { t } = useI18n();
/** 两页共用的打开与预览操作。 */
const sites = useSitesStore();
</script>

<template>
  <article class="site-entry" :class="{ surface: view !== 'list' }" :data-view="view">
    <button
      v-if="view !== 'list'" class="thumbnail"
      :aria-label="t(site.running ? 'sites.open' : 'sites.start') + ' · ' + siteName(site)"
      @click="sites.open(site)"
    >
      <img v-if="!site.name" :src="'/previews/' + site.id + '.webp'" alt="" />
      <PanelsTopLeft v-else class="no-snapshot" />
      <span v-if="view === 'recent'" class="open-arrow"><ArrowUpRight /></span>
    </button>
    <div class="entry-info">
      <SiteIcon :id="site.id" />
      <button class="entry-name truncate" :title="siteName(site)" @click="sites.open(site)">
        {{ siteName(site) }}
      </button>
      <template v-if="view !== 'recent'">
        <span class="entry-status" :class="{ online: site.running }">
          {{ t(site.running ? "sites.running" : "sites.stopped") }}
        </span>
        <span class="entry-address" :title="site.running ? 'localhost:' + site.port : undefined">
          <template v-if="site.running"><span>localhost:</span>{{ site.port }}</template>
        </span>
        <button class="text-action launch" @click="sites.open(site)">
          <ExternalLink v-if="site.running" /><Play v-else />
          {{ t(site.running ? "sites.open" : "sites.start") }}
        </button>
        <button
          v-if="view === 'list' && site.running" class="text-action stop" @click="site.running = false"
        >
          <Square /> {{ t("sites.stop") }}
        </button>
      </template>
      <SiteMenu :site="site" />
    </div>
  </article>
</template>

<style scoped>
.site-entry { min-width: 0; }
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
.thumbnail img {
  position: absolute;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center top;
  transform-origin: right top;
  transition: transform var(--motion-panel) var(--ease-out-soft);
}
.thumbnail:hover img { transform: scale(1.018); }
.thumbnail:active img { transform: scale(1); transition-duration: var(--motion-press); }
.thumbnail .no-snapshot { width: 2.5rem; height: 2.5rem; color: var(--muted-foreground); }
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
.entry-name {
  font-size: 1rem;
  width: 100%;
  text-align: left;
  font-weight: 580;
  letter-spacing: -.01em;
}
.entry-name:hover { color: var(--highlight); }
.launch svg, .stop svg { transition: scale var(--motion-control) var(--ease-rebound); }
.launch:hover svg, .stop:hover svg { scale: 1.08; }
.stop:hover { color: var(--destructive); }
.entry-status {
  display: inline-flex;
  align-items: center;
  gap: .45rem;
  white-space: nowrap;
}
.entry-status::before {
  content: "";
  width: .48rem;
  height: .48rem;
  border-radius: 50%;
  background: var(--offline);
}
.entry-status.online::before { background: var(--online); }
.entry-address { color: var(--muted-foreground); user-select: text; white-space: nowrap; }
.entry-info :deep([data-slot="button"]) { color: var(--muted-foreground); }
.entry-info :deep([data-slot="button"] svg) { width: 1.18rem; height: 1.18rem; }
[data-view="recent"] .entry-info { grid-template-columns: auto minmax(0, 1fr) auto; }
[data-view="grid"] .entry-info {
  grid-template-columns: auto auto minmax(0, 1fr) auto auto;
  grid-template-rows: 20px 16px;
  align-content: center;
  min-height: 56px;
}
[data-view="grid"] .entry-info > :not(.entry-name, .entry-status, .entry-address) { grid-row: 1 / 3; }
[data-view="grid"] .entry-name { grid-column: 2 / 4; grid-row: 1; }
[data-view="grid"] .entry-status, [data-view="grid"] .entry-address {
  grid-row: 2;
  font-size: .82rem;
  color: var(--muted-foreground);
}
[data-view="grid"] .entry-status { grid-column: 2; gap: 4px; }
[data-view="grid"] .entry-address { grid-column: 3; }
[data-view="grid"] .launch { font-size: .89rem; gap: 4px; }
[data-view="list"] .entry-info {
  grid-template-columns: auto minmax(0, 1fr) minmax(5.6rem, .6fr) minmax(7.6rem, 2.5fr) 5.2rem 5.2rem auto;
  column-gap: 16px;
  padding-inline: 0;
  min-height: 48px;
  font-size: .92rem;
}
[data-view="list"] .entry-info > :last-child { grid-column: 7; }
[data-view="list"] .entry-status { gap: 8px; }
[data-view="list"] + [data-view="list"] { box-shadow: inset 0 1px var(--border); }
[data-view="list"] .entry-name { font-size: .97rem; }
[data-view="list"] .entry-status { color: var(--muted-foreground); }
[data-view="list"] .text-action { font-size: .9rem; }
/* 窄卡片收紧信息栏的空白，留出预览高度，保留站名、端口和操作。 */
@container (max-width: 21rem) {
  [data-view="recent"] .entry-info { min-height: 40px; }
  [data-view="grid"] .entry-info { min-height: 52px; padding-inline: 4px 0; column-gap: 4px; }
  [data-view="grid"] .site-icon { margin-right: 4px; }
  .launch { padding-inline: .2rem; }
}
@container (max-width: 20.5rem) {
  .entry-address span { display: none; }
}
@media (max-width: 900px) {
  [data-view="list"] .entry-info {
    grid-template-columns: auto minmax(0, 1fr) 5.5rem 8.5rem 4.8rem 4.8rem auto;
    gap: 8px;
  }
  [data-view="list"] .entry-status { gap: 4px; }
  [data-view="recent"] .entry-name { font-size: .98rem; }
}
@media (max-width: 700px) {
  [data-view="list"] .entry-info { gap: .45rem; }
  [data-view="list"] .entry-name { font-size: .94rem; }
}
@media (max-width: 579px) {
  [data-view="list"] .entry-info {
    grid-template-columns: auto minmax(0, 1fr) auto auto;
    grid-template-rows: 1.45rem 1.2rem;
    row-gap: 0;
    min-height: 3.8rem;
    align-content: center;
  }
  [data-view="list"] .site-icon { grid-area: 1 / 1 / 3 / 2; }
  [data-view="list"] .entry-name { grid-area: 1 / 2; }
  [data-view="list"] .entry-status { grid-area: 2 / 2; font-size: .83rem; }
  [data-view="list"] .launch { grid-area: 1 / 3 / 3 / 4; }
  [data-view="list"] .entry-info > :last-child { grid-area: 1 / 4 / 3 / 5; }
  [data-view="list"] .entry-address, [data-view="list"] .stop { display: none; }
}
</style>
