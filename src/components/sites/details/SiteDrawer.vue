<script setup lang="ts">
/** @file 网站详情与全站趋势共用的右侧面板。保留当前页面、筛选及滚动位置。 */
import {
  DialogContent, DialogOverlay, DialogPortal, DialogRoot,
  TabsContent, TabsList, TabsRoot, TabsTrigger,
} from "reka-ui";
import { computed, useTemplateRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import SelectionPill from "@/components/common/SelectionPill.vue";
import SiteLogs from "@/components/logs/SiteLogs.vue";
import SiteDrawerHeader from "@/components/sites/details/SiteDrawerHeader.vue";
import SiteOverview from "@/components/sites/details/SiteOverview.vue";
import SiteRunActions from "@/components/sites/details/SiteRunActions.vue";
import SiteSettings from "@/components/sites/details/SiteSettings.vue";
import TrafficPanel from "@/components/statistics/TrafficPanel.vue";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import { activeSiteTrigger, siteFocusTarget } from "@/features/panels/siteFocus";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";
import { detailTabs, useSitePanelsStore } from "@/stores/sitePanels";

const sites = useSitesStore();
const panels = useSitePanelsStore();
const { t } = useI18n();
const settings = useTemplateRef("settings");

/** 面板退场期间保留内容。 */
const panel = computed<typeof panels.drawer>(previous => panels.drawer ?? previous ?? null);
/** 打开时按 ID 读取当前网站，删除后的退场动画保留刚刚显示的记录。 */
const site = computed<Site | undefined>(previous => {
  if (!panels.drawer) return previous;
  const id = panels.drawer.siteId;
  return id ? sites.byId.get(id) ?? previous : undefined;
});

/** 菜单关闭后其选项会被卸载，需要记录真正的菜单入口。 */
let trigger: HTMLElement | null;

watch(() => panels.drawer, next => {
  if (!next) return;
  trigger = activeSiteTrigger() ?? document.querySelector<HTMLElement>(".page-scroll button:focus");
}, { flush: "sync" });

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
      <DialogContent v-if="panel" class="site-drawer" @close-auto-focus="restoreFocus">
        <SiteDrawerHeader :site="site" />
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
              <TabsContent value="logs"><SiteLogs :key="site.id" :id="site.id" /></TabsContent>
            </div>
          </ScrollArea>
        </TabsRoot>
        <ScrollArea v-else class="drawer-scroll" type="auto">
          <div class="drawer-body"><TrafficPanel :sites="sites.items" :initial="panel.metric" aggregate /></div>
        </ScrollArea>
        <footer v-if="site && panel.tab !== 'traffic'" class="drawer-footer">
          <small role="status" :class="{ feedback: settings?.notice }">
            {{ settings?.notice || (panel.tab === "settings" ? t("detail.builtin") : "") }}
          </small>
          <Button v-if="panel.tab === 'settings'" type="submit" form="edit-site" :disabled="settings?.busy">
            {{ t("detail.save") }}
          </Button>
          <SiteRunActions v-else :site="site" />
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
  border-radius: var(--dialog-radius) 0 0 var(--dialog-radius);
  overflow: clip;
  background: var(--card);
  box-shadow: var(--floating-shadow);
  font-size: .93rem;
}
.site-drawer[data-state="open"] { animation: slide-in var(--motion-panel) var(--ease-out-soft); }
.site-drawer[data-state="closed"] { animation: slide-out var(--motion-control) ease-in forwards; pointer-events: none; }
@keyframes slide-in { from { transform: translateX(100%); } }
@keyframes slide-out { to { transform: translateX(100%); } }
.drawer-tabs, .drawer-scroll { flex: 1; min-height: 0; }
.drawer-tabs { display: flex; flex-direction: column; }
.drawer-tabs > .compact-tabs { margin: 0 var(--drawer-gap); flex-shrink: 0; }
.drawer-tabs > .compact-tabs button {
  flex: 1;
  min-height: 30px;
  padding: 2px 4px 1px;
  font-size: .9rem;
  line-height: normal;
}
.drawer-scroll [data-slot="scroll-area-viewport"] { overscroll-behavior: contain; }
.drawer-scroll [data-slot="scroll-area-viewport"] > div { width: 100%; table-layout: fixed; }
.drawer-body { padding: 16px var(--drawer-gap) 24px; }
.drawer-body [role="tabpanel"] { outline: none; animation: drawer-content var(--motion-control) var(--ease-out-soft); }
@keyframes drawer-content { from { opacity: .45; translate: 0 4px; } }
.drawer-body h3 { font-size: 1rem; font-weight: 610; }
.drawer-body .subtle, .drawer-footer small { color: var(--muted-foreground); font-size: .84rem; }
.drawer-footer {
  display: flex;
  align-items: center;
  gap: 8px;
  border-top: 1px solid var(--border);
  min-height: 52px;
  padding: 12px var(--drawer-gap);
}
.drawer-footer small { margin-right: auto; line-height: 1.45; }
.drawer-footer .feedback { color: var(--highlight); animation: drawer-content var(--motion-control) var(--ease-out-soft); }
@media (max-height: 560px), (max-width: 420px) {
  .site-drawer { --drawer-gap: 16px; }
  .drawer-footer { padding-block: 8px; }
}
</style>
