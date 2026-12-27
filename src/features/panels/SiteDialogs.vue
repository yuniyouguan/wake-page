<script setup lang="ts">
/** @file 搜索、静态入口检测、导入结果与网站快照共用的弹窗容器。 */
import { Check, Plus, Search, X } from "@lucide/vue";
import { useEventListener, useTimeoutFn } from "@vueuse/core";
import {
  DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle,
} from "reka-ui";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import AddSiteForm from "@/features/site-import/AddSiteForm.vue";
import SitePreview from "@/features/panels/SitePreview.vue";
import SiteSearch from "@/features/search/SiteSearch.vue";
import { useSiteDialogMotion } from "@/features/panels/useSiteDialogMotion";
import type { Imported } from "@/features/sites/types";
import { useSitesStore } from "@/features/sites/store";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 弹窗文案。 */
const { t } = useI18n();
/** 搜索和添加共用网站库。 */
const sites = useSitesStore();
/** 统一处理站点预览与详情入口。 */
const panels = useSitePanelsStore();
/** 弹窗打开和退出时按触发来源交接位置与焦点。 */
const { entry, onOpen, onClose } = useSiteDialogMotion();
/** 关闭时留住当前面板，避免退场中的弹窗突然缩成空框。 */
const panel = computed<typeof panels.dialog>(previous => panels.dialog ?? previous ?? null);
/** 当前预览的站点。 */
const preview = computed(() => {
  const current = panel.value;
  return current && typeof current === "object" ? sites.byId.get(current.siteId) : undefined;
});
/** 只显示已经实际写入或找到的记录。 */
const saved = ref<Imported>();

/** 在任一页面使用快捷键搜索。 */
useEventListener("keydown", event => {
  if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== "k") return;
  event.preventDefault();
  panels.showDialog("search");
});

/** 完成提示短暂停留，用户也可以随时按 Esc 或点击外部提前关闭。 */
const { start: dismissLater, stop: cancelDismiss } = useTimeoutFn(() => {
  if (panels.dialog === "added") panels.dialog = null;
}, 1200, { immediate: false });

/** 表单完成后在原位显示成功结果，已提前离开时不抢占新弹窗。 */
function submitSite(result: Imported) {
  if (panels.dialog !== "add") return;
  saved.value = result;
  panels.dialog = "added";
  dismissLater();
}

watch(() => panels.dialog, next => {
  if (next !== "added") cancelDismiss();
});
</script>

<template>
  <DialogRoot :open="!!panels.dialog" @update:open="open => { if (!open) panels.dialog = null }">
    <DialogPortal>
      <DialogOverlay class="modal-shade" :data-entry="entry" />
      <DialogContent
        class="modal-panel" :data-entry="entry"
        :class="{ 'snapshot-panel': preview, 'added-panel': panel === 'added' }"
        @open-auto-focus="onOpen" @close-auto-focus="onClose"
      >
        <span v-if="entry" class="entry-face" aria-hidden="true">
          <Search v-if="entry === 'search'" />
          <template v-else><Plus />{{ t("sites.add") }}</template>
        </span>
        <div class="modal-body">
          <ScrollArea class="modal-scroll" type="auto">
            <SiteSearch v-if="panel === 'search'" />
            <AddSiteForm v-else-if="panel === 'add'" @add="submitSite" />
            <div v-else-if="panel === 'added' && saved" class="add-result" role="status">
              <span aria-hidden="true"><Check /></span>
              <div class="min-w-0">
                <DialogTitle>{{ t(saved.created ? "inspection.added" : "inspection.existing") }}</DialogTitle>
                <DialogDescription class="truncate">{{ saved.site.name }}</DialogDescription>
              </div>
            </div>
            <SitePreview v-else-if="preview" :site="preview" />
          </ScrollArea>
          <DialogClose as-child>
            <Button size="icon" variant="ghost" class="absolute right-4 top-4" :aria-label="t('app.close')">
              <X />
            </Button>
          </DialogClose>
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>

<style>
/* 背景轻退时仍能辨认原页面。固定标题栏和窗口按钮，菜单不触发整页退后。 */
.page-scroll { transition: scale var(--motion-control) var(--ease-out-soft); }
body:has(.modal-shade[data-state="open"]) .page-scroll {
  scale: .988;
  transition-duration: var(--motion-panel);
}
.modal-shade { position: fixed; inset: 0; background: #080e225e; backdrop-filter: blur(4px); }
.modal-shade[data-state="open"] { animation: shade-in var(--motion-control) ease-out; }
.modal-shade[data-state="closed"] { animation: shade-out var(--motion-control) ease-in forwards; }
.modal-panel[data-state="open"] { animation: panel-in var(--motion-panel) var(--ease-out-soft); }
.modal-panel[data-state="closed"] { animation: panel-out var(--motion-control) ease-in forwards; pointer-events: none; }
@keyframes shade-in { from { opacity: var(--shade-from, 0); } }
@keyframes shade-out {
  from { opacity: var(--shade-from, 1); }
  to { opacity: 0; }
}
@keyframes panel-in {
  from { opacity: var(--panel-opacity, 0); transform: var(--panel-from, translateY(10px) scale(.97)); }
  55% { opacity: 1; }
}
@keyframes panel-out {
  from { opacity: var(--panel-opacity, 1); transform: var(--panel-from, none); }
  to { opacity: 0; transform: var(--panel-to, translateY(5px) scale(.98)); }
}
.modal-panel {
  position: fixed;
  inset: 50% auto auto 50%;
  translate: -50% -50%;
  border-radius: var(--panel-radius);
  width: min(26rem, 92vw);
}
.modal-body { position: relative; border-radius: inherit; }
/* 同一任务内换内容时，遮罩和焦点范围不重建。底板从上一步的实测尺寸过渡。 */
.modal-panel::before {
  content: "";
  position: absolute;
  inset: 0;
  border-radius: inherit;
  background: var(--popover);
  box-shadow: var(--floating-shadow);
  pointer-events: none;
}
.modal-panel[data-swapped]::before { animation: surface-resize var(--motion-panel) var(--ease-out-soft); }
.modal-panel[data-swapped] .modal-body > :is(.modal-scroll, button) {
  animation: reveal-content var(--motion-control) var(--ease-out-soft) calc(2 * var(--motion-step)) backwards;
}
/* 从单条搜索结果放大时，等底板覆盖快照四角再显露内容。 */
.snapshot-panel[data-swapped] .modal-body > :is(.modal-scroll, button) { animation-delay: calc(3 * var(--motion-step)); }
@keyframes surface-resize { from { transform: var(--surface-from); } }
@keyframes reveal-content { from { opacity: 0; translate: 0 4px; } }

/* 0 是展开的面板，1 是原按钮。位置与外形共用进度，中途关闭也能沿原路收回。 */
@property --dialog-fold {
  syntax: "<number>";
  inherits: true;
  initial-value: 0;
}
.modal-panel[data-entry][data-state="open"] {
  animation: unfold-dialog calc(var(--motion-panel) + var(--motion-press)) cubic-bezier(.26, .72, .25, 1.055);
}
.modal-panel[data-entry][data-state="closed"] {
  animation: fold-dialog var(--motion-panel) cubic-bezier(.4, 0, .48, 1) forwards;
}
.modal-shade[data-entry][data-state="closed"] { animation-duration: var(--motion-panel); }
@keyframes unfold-dialog {
  from {
    transform: var(--panel-from, var(--entry-offset));
    --dialog-fold: var(--fold-from, 1);
    opacity: var(--panel-opacity, 1);
  }
  to { transform: none; --dialog-fold: 0; }
}
@keyframes fold-dialog {
  from { transform: var(--panel-from, none); --dialog-fold: var(--fold-from, 0); }
  to { transform: var(--entry-offset); --dialog-fold: 1; }
}
/* 底板按入口的宽高展开。正文始终等比缩放，在按钮图文淡出时接上。 */
.modal-panel[data-entry] {
  --edge-x: calc((50% - var(--entry-width) / 2) * var(--dialog-fold));
  --edge-y: calc((50% - var(--entry-height) / 2) * var(--dialog-fold));
  --corner: calc(var(--panel-radius) + (var(--entry-radius) - var(--panel-radius)) * var(--dialog-fold));
  --entry-tint: clamp(0%, var(--dialog-fold) * 300% - 58%, 100%);
}
/* 放大镜是透明按钮，离开标题栏时尽快衬上实色底板。 */
.modal-panel[data-entry="search"] { --entry-tint: clamp(0%, var(--dialog-fold) * 450% - 350%, 100%); }
.modal-panel[data-entry]::before {
  inset: var(--edge-y) var(--edge-x);
  border-radius: var(--corner);
  background: color-mix(in srgb, var(--popover), var(--entry-fill) var(--entry-tint));
}
.modal-panel[data-entry] .modal-body {
  scale: clamp(.4, 1 - var(--dialog-fold) * .96, 1);
  opacity: clamp(0, 1.1 - var(--dialog-fold) * 2.5, 1);
}
/* 动画期间由弹窗接替按钮图文，原入口保留布局和键盘焦点。 */
body:has(.modal-panel[data-entry="add"]) [data-dialog-trigger="add"],
body:has(.modal-panel[data-entry="search"]) [data-dialog-trigger="search"] { opacity: 0; }
.entry-face {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  color: var(--primary-foreground);
  font-size: .93rem;
  font-weight: 500;
  scale: calc(1.45 - var(--dialog-fold) * .45);
  opacity: clamp(0, var(--dialog-fold) * 4 - 1.2, 1);
  pointer-events: none;
}
.entry-face svg { width: 1.12rem; height: 1.12rem; }
[data-entry="search"] .entry-face svg { width: 1.17rem; height: 1.17rem; color: var(--foreground); }

.modal-scroll { max-height: 90dvh; border-radius: inherit; }
.modal-scroll > [data-slot="scroll-area-viewport"] { padding: 1.4rem; }
.modal-scroll > [data-slot="scroll-area-viewport"] > div { width: 100%; table-layout: fixed; }
.modal-panel h2 { font-size: 1.3rem; padding-right: 2.1rem; }
.modal-panel p { font-size: .87rem; color: var(--muted-foreground); margin-top: .5rem; }
.modal-panel form, .modal-panel label { display: flex; flex-direction: column; gap: 8px; }
.modal-panel form { margin-top: 16px; gap: 16px; }
.modal-panel label { font-size: .92rem; font-weight: 500; }
.modal-panel input {
  padding: .58rem .8rem;
  border-radius: .55rem;
  border: 1px solid var(--border);
  width: 100%;
  background: var(--background);
  font-weight: 400;
}
.modal-panel .search-field { position: relative; margin: 1rem 0 .45rem; }
.added-panel { width: min(22rem, 92vw); }
.added-panel .modal-body > button { inset-block: 0; margin-block: auto; }
.add-result { display: flex; align-items: center; gap: 12px; padding-right: 28px; }
.add-result h2 { font-size: 1.07rem; padding: 0; }
.add-result p { margin-top: 2px; }
.add-result > span {
  display: grid;
  place-items: center;
  flex: none;
  width: 32px;
  height: 32px;
  border-radius: 50%;
  background: var(--primary);
  color: var(--primary-foreground);
  animation: result-check var(--motion-panel) var(--ease-rebound) var(--motion-step) backwards;
}
.add-result svg { width: 18px; height: 18px; stroke-width: 2.5; }
/* Lucide 的勾从右上起笔，反向描边让短笔画先出现。 */
.add-result svg path {
  stroke-dasharray: 23;
  animation: draw-check var(--motion-panel) ease-out calc(3 * var(--motion-step)) backwards;
}
@keyframes result-check { from { scale: .72; } }
@keyframes draw-check { from { stroke-dashoffset: -23; } to { stroke-dashoffset: 0; } }
</style>
