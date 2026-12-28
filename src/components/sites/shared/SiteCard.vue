<script setup lang="ts">
/** 快速启动和网站库共用缩略图。拖动事件与定位标记保留在卡片根元素。 */
import { ArrowUpRight } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import SiteActions from "@/components/sites/shared/SiteActions.vue";
import SiteCover from "@/components/sites/shared/SiteCover.vue";
import SiteFavoriteButton from "@/components/sites/shared/SiteFavoriteButton.vue";
import SiteIdentity from "@/components/sites/shared/SiteIdentity.vue";
import SiteStatus from "@/components/sites/shared/SiteStatus.vue";
import { useRuntimeStore } from "@/features/runtime/store";
import { siteAddress } from "@/features/sites/format";
import type { Site } from "@/features/sites/types";
import "@/components/sites/shared/site-layout.css";

const props = defineProps<{ site: Site; quick?: boolean }>();
const { t } = useI18n();
const runtime = useRuntimeStore();
const controls = computed(() => runtime.controls(props.site));
</script>

<template>
  <article class="site-entry surface" data-site-entry="card" :data-view="quick ? 'recent' : 'grid'">
    <button
      class="thumbnail" data-site-thumbnail :disabled="controls.busy"
      :aria-label="t(controls.openLabel) + ' · ' + site.name" @click="runtime.control(site.id, 'open')"
    >
      <SiteCover :site="site" />
      <span v-if="quick" class="open-arrow"><ArrowUpRight /></span>
    </button>
    <div class="entry-info">
      <SiteIdentity :site="site" :quick="quick" />
      <SiteActions v-if="quick" :site="site">
        <SiteFavoriteButton :site="site" size="icon" />
      </SiteActions>
      <template v-else>
        <SiteStatus :status="site.live.status" />
        <span class="entry-address" :title="siteAddress(site, site.live.url)">
          <template v-if="site.live.url">{{ siteAddress(site, site.live.url) }}</template>
        </span>
        <SiteActions :site="site" />
      </template>
    </div>
  </article>
</template>

<style scoped>
.site-entry {
  --card-inset: 4px;
  container-type: inline-size;
  padding: var(--card-inset) var(--card-inset) 0;
}
.thumbnail {
  display: grid;
  place-items: center;
  width: 100%;
  position: relative;
  overflow: hidden;
  aspect-ratio: 960 / 578;
  max-height: var(--preview-limit);
  border-radius: calc(var(--panel-radius) - var(--card-inset));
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
  border-radius: 50%; corner-shape: round;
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
[data-view="recent"] .entry-info { grid-template-columns: minmax(0, 1fr) auto; }
.site-entry :deep(.favorite[aria-pressed="false"]:not(:focus-visible)) { opacity: 0; }
.site-entry:hover :deep(.favorite[aria-pressed="false"]) { opacity: 1; }
[data-view="grid"] .entry-info {
  grid-template-columns: auto auto minmax(0, 1fr) auto;
  grid-template-rows: 20px 16px;
  align-content: center;
  min-height: 56px;
}
[data-view="grid"] .identity { display: contents; }
[data-view="grid"] :deep(.site-icon) { grid-area: 1 / 1 / 3 / 2; }
[data-view="grid"] .entry-actions { grid-area: 1 / 4 / 3 / 5; gap: 4px; }
[data-view="grid"] :deep(.entry-name) { grid-column: 2 / 4; grid-row: 1; }
[data-view="grid"] .entry-status, [data-view="grid"] .entry-address {
  grid-row: 2;
  font-size: .82rem;
}
[data-view="grid"] .entry-status { grid-column: 2; gap: 4px; }
[data-view="grid"] .entry-address { grid-column: 3; }
[data-view="grid"] :deep(.launch) { font-size: .89rem; }
/* 窄卡片优先保留名称、端口和常用操作。 */
@container (max-width: 21rem) {
  [data-view="recent"] .entry-info { min-height: 40px; }
  [data-view="grid"] .entry-info { min-height: 52px; padding-inline: 4px 0; column-gap: 4px; }
  [data-view="grid"] :deep(.site-icon) { margin-right: 4px; }
  .entry-info :deep(.launch) { padding-inline: .2rem; }
}
@container (max-width: 20.5rem) {
  [data-view="grid"] .entry-address span { display: none; }
}
@media (max-width: 900px) {
  [data-view="recent"] :deep(.entry-name) { font-size: .95rem; }
  [data-view="recent"] .entry-info { gap: 4px; padding-inline: 4px 0; }
  [data-view="recent"] .identity { gap: 4px; }
}
</style>
