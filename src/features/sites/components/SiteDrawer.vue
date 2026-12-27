<script setup lang="ts">
/** @file 网站详情与全站趋势共用的右侧面板。保留当前页面、筛选及滚动位置。 */
import { ChartNoAxesCombined, Play, RotateCw, Square, Star, X } from "@lucide/vue";
import {
  DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle,
  TabsContent, TabsList, TabsRoot, TabsTrigger,
} from "reka-ui";
import { computed, useTemplateRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import SelectionPill from "@/components/common/SelectionPill.vue";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import SiteIcon from "@/features/sites/components/SiteIcon.vue";
import SiteLogs from "@/features/sites/components/SiteLogs.vue";
import SiteOverview from "@/features/sites/components/SiteOverview.vue";
import SiteSettings from "@/features/sites/components/SiteSettings.vue";
import SiteStatus from "@/features/sites/components/SiteStatus.vue";
import { siteFocusTarget } from "@/features/sites/composables/useSiteDialogMotion";
import { siteName } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";
import TrafficPanel from "@/features/statistics/TrafficPanel.vue";
import { detailTabs, useSitePanelsStore } from "@/stores/sitePanels";

/** 站点和全站统计入口。 */
const sites = useSitesStore();
/** 统一处理站点预览与详情入口。 */
const panels = useSitePanelsStore();
/** 详情页签和操作文案。 */
const { t } = useI18n();
/** 面板退场期间保留内容。 */
const panel = computed<typeof panels.drawer>(previous => panels.drawer ?? previous ?? null);
/** 打开时按 ID 读取当前网站，删除后的退场动画保留刚刚显示的记录。 */
const site = computed<Site | undefined>(previous => {
  if (!panels.drawer) return previous;
  const id = panels.drawer.siteId;
  return id ? sites.byId.get(id) : undefined;
});
/** 配置保存或识别后，结果显示在始终可见的底栏。 */
const settings = useTemplateRef("settings");
/** 当前网站是否在快速启动收藏中。 */
const favorite = computed(() => site.value && sites.isFavorite(site.value.id));
/** 菜单关闭后其选项会被卸载，需要记录真正的菜单入口。 */
let trigger: HTMLElement | null;

watch(() => panels.drawer, next => {
  if (!next) return;
  trigger = document.querySelector<HTMLElement>('.site-entry button[aria-expanded="true"], .page-scroll button:focus');
}, { flush: "sync" });

/** 矮窗口中概览的首屏放不下开关，从共享入口打开时直接定位到操作处。 */
function focusSection(event: Event) {
  if (!panel.value?.focusSharing) return;
  const control = (event.target as HTMLElement).querySelector<HTMLElement>(".share-switch");
  if (!control) return;
  event.preventDefault();
  control.focus({ preventScroll: true });
  control.scrollIntoView({ block: "center" });
}

/** 网站被移除或不再符合筛选时，把焦点交还当前的筛选项。 */
function restoreFocus(event: Event) {
  event.preventDefault();
  if (panels.dialog) return;
  siteFocusTarget(trigger)?.focus({ preventScroll: true });
  trigger = null;
}
</script>

<template>
  <DialogRoot :open="!!panels.drawer" @update:open="open => { if (!open) panels.drawer = null }">
    <DialogPortal>
      <DialogOverlay class="modal-shade drawer-shade" />
      <DialogContent v-if="panel" class="site-drawer" @open-auto-focus="focusSection" @close-auto-focus="restoreFocus">
        <header class="drawer-heading">
          <SiteIcon v-if="site" :id="site.id" />
          <span v-else class="trend-icon"><ChartNoAxesCombined /></span>
          <div class="min-w-0 flex-1">
            <DialogTitle class="truncate">{{ site ? siteName(site) : t("detail.traffic") }}</DialogTitle>
            <DialogDescription v-if="site" class="drawer-subtitle">
              <SiteStatus :site="site" />
              <span>{{ site.type }}</span>
              <span>{{ t("categories." + site.category) }}</span>
            </DialogDescription>
            <DialogDescription v-else class="drawer-subtitle">{{ t("home.all") }}</DialogDescription>
          </div>
          <Button
            v-if="site" variant="ghost" size="icon-lg" :aria-pressed="favorite" class="drawer-star"
            :aria-label="t(favorite ? 'sites.unfavorite' : 'sites.favorite')" @click="sites.toggleFavorite(site.id)"
          >
            <Star :fill="favorite ? 'currentColor' : 'none'" />
          </Button>
          <DialogClose as-child>
            <Button variant="ghost" size="icon-lg" :aria-label="t('app.close')"><X /></Button>
          </DialogClose>
        </header>
        <TabsRoot v-if="site" v-model="panel.tab" class="drawer-tabs">
          <TabsList class="segments compact-tabs" :aria-label="t('sites.details')">
            <SelectionPill :value="panel.tab" />
            <TabsTrigger v-for="tab in detailTabs" :key="tab" :value="tab">{{ t("detail." + tab) }}</TabsTrigger>
          </TabsList>
          <ScrollArea :key="panel.tab" class="drawer-scroll" type="auto">
            <div class="drawer-body">
              <TabsContent value="overview"><SiteOverview :site="site" /></TabsContent>
              <TabsContent value="settings"><SiteSettings ref="settings" :site="site" /></TabsContent>
              <TabsContent value="traffic"><TrafficPanel :sites="[site]" :initial="panel.metric" /></TabsContent>
              <TabsContent value="logs"><SiteLogs :site="site" /></TabsContent>
            </div>
          </ScrollArea>
        </TabsRoot>
        <ScrollArea v-else class="drawer-scroll" type="auto">
          <div class="drawer-body"><TrafficPanel :sites="sites.items" :initial="panel.metric" aggregate /></div>
        </ScrollArea>
        <footer class="drawer-footer">
          <small role="status" :class="{ feedback: settings?.notice }">{{ settings?.notice || t("detail.demo") }}</small>
          <template v-if="site && (panel.tab === 'overview' || panel.tab === 'logs')">
            <template v-if="site.startedAt">
              <Button variant="outline" @click="sites.restart(site.id)">
                <RotateCw data-icon="inline-start" /> {{ t("sites.restart") }}
              </Button>
              <Button variant="destructive" @click="sites.stop(site.id)">
                <Square data-icon="inline-start" /> {{ t("sites.stop") }}
              </Button>
            </template>
            <Button v-else @click="sites.start(site.id)">
              <Play data-icon="inline-start" /> {{ t(site.failedPort ? "sites.retry" : "sites.start") }}
            </Button>
          </template>
          <Button v-if="site && panel.tab === 'settings'" type="submit" form="edit-site" :disabled="settings?.checking">
            {{ t("detail.save") }}
          </Button>
        </footer>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>

<style>
/* 仅遮罩淡入，面板沿右侧边缘平稳移动，页签和操作栏固定在视口内。 */
.drawer-shade { background: #080e2240; backdrop-filter: blur(2px); }
.site-drawer {
  --drawer-gap: 22px;
  position: fixed;
  inset: 0 0 0 auto;
  width: min(448px, 96vw);
  display: flex;
  flex-direction: column;
  background: var(--card);
  box-shadow: var(--floating-shadow);
  font-size: .93rem;
}
.site-drawer[data-state="open"] { animation: slide-in var(--motion-panel) var(--ease-out-soft); }
.site-drawer[data-state="closed"] { animation: slide-out var(--motion-control) ease-in forwards; pointer-events: none; }
@keyframes slide-in { from { transform: translateX(100%); } }
@keyframes slide-out { to { transform: translateX(100%); } }
.drawer-heading, .drawer-footer, .drawer-subtitle { display: flex; align-items: center; gap: 8px; }
.drawer-heading { padding: 20px var(--drawer-gap) 16px; }
.drawer-heading .site-icon, .trend-icon {
  display: grid;
  place-items: center;
  width: 40px;
  height: 40px;
  border-radius: 12px;
  margin-right: 4px;
}
.trend-icon { background: var(--selection); color: var(--highlight); }
.drawer-heading :is(.site-icon, .trend-icon) svg { width: 23px; height: 23px; }
.drawer-heading h2 { font-size: 1.22rem; }
.drawer-subtitle { color: var(--muted-foreground); font-size: .85rem; margin-top: 2px; }
.drawer-subtitle > span + span { line-height: 1; border-left: 1px solid var(--border); padding-left: 8px; }
.drawer-star[aria-pressed="true"] { color: #e7a129; }
.drawer-tabs, .drawer-scroll { flex: 1; min-height: 0; }
.drawer-tabs { display: flex; flex-direction: column; }
.drawer-tabs > .compact-tabs { margin: 0 var(--drawer-gap); flex-shrink: 0; }
.drawer-tabs > .compact-tabs button { flex: 1; min-height: 30px; padding-inline: 4px; font-size: .9rem; }
.drawer-scroll [data-slot="scroll-area-viewport"] { overscroll-behavior: contain; }
.drawer-scroll [data-slot="scroll-area-viewport"] > div { width: 100%; table-layout: fixed; }
.drawer-body { padding: 16px var(--drawer-gap) 24px; }
.drawer-body [role="tabpanel"] { outline: none; animation: drawer-content var(--motion-control) var(--ease-out-soft); }
@keyframes drawer-content { from { opacity: .45; translate: 0 4px; } }
.drawer-body h3 { font-size: 1rem; font-weight: 610; }
.drawer-body .subtle, .drawer-footer small { color: var(--muted-foreground); font-size: .84rem; }
.drawer-footer {
  border-top: 1px solid var(--border);
  min-height: 52px;
  padding: 12px var(--drawer-gap);
}
.drawer-footer small { margin-right: auto; line-height: 1.45; }
.drawer-footer .feedback { color: var(--highlight); animation: drawer-content var(--motion-control) var(--ease-out-soft); }
@media (max-height: 560px), (max-width: 420px) {
  .site-drawer { --drawer-gap: 16px; }
  .drawer-heading { padding-block: 12px; }
  .drawer-footer { padding-block: 8px; }
}
</style>
