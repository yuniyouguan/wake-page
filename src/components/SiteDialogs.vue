<script setup lang="ts">
/** @file 搜索、模拟添加与网站快照共用的弹窗容器。 */
import { ArrowUpRight, Check, PanelsTopLeft, Plus, Search, X } from "@lucide/vue";
import { useTimeoutFn } from "@vueuse/core";
import {
  DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle,
} from "reka-ui";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import SiteIcon from "@/components/SiteIcon.vue";
import { useSiteDialogMotion } from "@/composables/useSiteDialogMotion";
import { siteName, useSitesStore } from "@/stores/sites";

/** 弹窗文案。 */
const { t } = useI18n();
/** 跨页面的弹窗入口和演示数据。 */
const sites = useSitesStore();
/** 弹窗打开和退出时按触发来源交接位置与焦点。 */
const { entry, onOpen, onClose } = useSiteDialogMotion();
/** 关闭时留住当前面板，避免退场中的弹窗突然缩成空框。 */
const panel = computed<typeof sites.dialog>(previous => sites.dialog ?? previous ?? null);
/** 当前预览的站点。 */
const preview = computed(() => typeof panel.value === "object" ? panel.value : null);
/** 当前搜索关键词。 */
const query = ref("");
/** 待添加的网站名称。 */
const name = ref("");
/** 待展示的本地项目路径。 */
const folder = ref("");
/** 允许按显示名称或本机端口过滤。 */
const results = computed(() => {
  const keyword = query.value.trim().toLowerCase();
  return sites.sites.filter(site =>
    siteName(site).toLowerCase().includes(keyword) || `localhost:${site.port}`.includes(keyword),
  );
});

/** 完成提示短暂停留，用户也可以随时按 Esc 或点击外部提前关闭。 */
const { start: dismissLater, stop: cancelDismiss } = useTimeoutFn(() => {
  if (sites.dialog === "added") sites.dialog = null;
}, 1200, { immediate: false });

/** 先添加网站，再展示本次提交的结果，等待期间表单已移除。 */
function submitSite() {
  sites.add(name.value.trim(), folder.value.trim());
  dismissLater();
}

// 新一轮操作开始时清空输入。上次退场尚未结束就重开时也保留同样的初始状态。
watch(() => sites.dialog, (next, previous) => {
  if (!next || previous) return;
  cancelDismiss();
  query.value = "";
  name.value = "";
  folder.value = "";
});
</script>

<template>
  <DialogRoot :open="!!sites.dialog" @update:open="open => { if (!open) sites.dialog = null }">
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
            <template v-if="panel === 'search'">
              <DialogTitle>{{ t("app.search") }}</DialogTitle>
              <DialogDescription class="sr-only">{{ t("dialogs.search") }}</DialogDescription>
              <label class="search-field">
                <Search />
                <input
                  v-model="query" type="search" :placeholder="t('dialogs.search')" :aria-label="t('app.search')"
                  @keydown.enter.prevent="results[0] && sites.open(results[0])"
                />
              </label>
              <ScrollArea class="results" type="auto">
                <button
                  v-for="(site, index) in results" :key="site.id"
                  :style="{ '--step': Math.min(index, 3) }" @click="sites.open(site)"
                >
                  <SiteIcon :id="site.id" />
                  <span class="truncate">{{ siteName(site) }}</span>
                  <small v-if="site.running">localhost:{{ site.port }}</small>
                  <ArrowUpRight />
                </button>
                <p v-if="!results.length">{{ t("sites.empty") }}</p>
              </ScrollArea>
            </template>
            <template v-else-if="panel === 'add'">
              <DialogTitle>{{ t("sites.add") }}</DialogTitle>
              <DialogDescription>{{ t("dialogs.addHint") }}</DialogDescription>
              <form @submit.prevent="submitSite">
                <label>
                  {{ t("sites.name") }}
                  <input v-model="name" :placeholder="t('dialogs.nameExample')" required />
                </label>
                <label>
                  {{ t("dialogs.folder") }}
                  <input v-model="folder" :placeholder="t('dialogs.folderExample')" />
                </label>
                <div class="flex justify-end gap-2">
                  <DialogClose as-child>
                    <Button variant="ghost" type="button">{{ t("dialogs.cancel") }}</Button>
                  </DialogClose>
                  <Button :disabled="!name.trim()" type="submit">{{ t("sites.add") }}</Button>
                </div>
              </form>
            </template>
            <div v-else-if="panel === 'added'" class="add-result" role="status">
              <span aria-hidden="true"><Check /></span>
              <div class="min-w-0">
                <DialogTitle>{{ t("dialogs.added") }}</DialogTitle>
                <DialogDescription class="truncate">{{ name.trim() }}</DialogDescription>
              </div>
            </div>
            <template v-else-if="preview">
              <DialogTitle class="flex items-center gap-2">
                <SiteIcon :id="preview.id" />
                <span class="truncate">{{ siteName(preview) }}</span>
              </DialogTitle>
              <DialogDescription>{{ t("dialogs.demo") }}</DialogDescription>
              <img
                v-if="!preview.name" :src="'/previews/' + preview.id + '.webp'"
                :alt="siteName(preview)" width="960" height="578"
              />
              <div v-else class="no-image">
                <PanelsTopLeft />
                <span>{{ t("dialogs.noPreview") }}</span>
                <small v-if="preview.folder">{{ preview.folder }}</small>
              </div>
            </template>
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
body:has(.modal-panel[data-entry="add"]) .add-site,
body:has(.modal-panel[data-entry="search"]) .search-sites { opacity: 0; }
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
.search-field svg { position: absolute; left: .78rem; top: .76rem; }
.modal-panel .search-field input { padding-left: 2.3rem; }
/* 滚动条放在弹窗右侧留白中，筛选前后各条结果的右边缘保持不变。 */
.results {
  --result-row-height: 38px;
  max-height: round(down, 45dvh, var(--result-row-height));
  margin-right: -10px;
}
.results > [data-slot="scroll-area-viewport"] { padding-right: 10px; }
/* 打开时前几条结果依次跟进，键入后立即展示匹配项。 */
.modal-panel[data-state="open"] .search-field:has(input:placeholder-shown) + .results button {
  animation: result-in var(--motion-control) var(--ease-out-soft) calc(var(--step) * var(--motion-step)) backwards;
}
@keyframes result-in { from { opacity: .35; translate: 0 5px; } }
.results button {
  display: flex;
  align-items: center;
  min-height: var(--result-row-height);
  gap: 8px;
  padding: .45rem;
  width: 100%;
  border-radius: .55rem;
  font-size: .94rem;
}
.results button:hover, .results button:focus-visible { background: var(--muted); outline-offset: -2px; }
.results button > span:nth-child(2) { margin-right: auto; }
.results small, .results button > svg { color: var(--muted-foreground); }
/* 快照接近 5:3，按窗口高度收窄整个面板，让矮窗口里的图片也与标题对齐。 */
.snapshot-panel { width: min(46rem, 92vw, 100dvh + 2.8rem); }
.snapshot-panel img { width: 100%; height: auto; border-radius: .7rem; margin-top: 1rem; }
.no-image {
  margin-top: 1rem;
  display: grid;
  justify-items: center;
  gap: .5rem;
  padding: 2rem;
  background: var(--background);
  border-radius: .8rem;
  overflow-wrap: anywhere;
}
</style>
