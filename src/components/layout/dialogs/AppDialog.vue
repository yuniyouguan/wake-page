<script setup lang="ts">
/** @file 桌面弹窗共用的容器，统一处理快捷键、过渡、滚动与关闭。 */
import { CircleArrowUp, Plus, Search, X } from "@lucide/vue";
import { useEventListener } from "@vueuse/core";
import {
  DialogClose, DialogContent, DialogOverlay, DialogPortal, DialogRoot,
} from "reka-ui";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import UpdateDialog from "@/components/layout/updates/UpdateDialog.vue";
import ApplicationLogs from "@/components/logs/ApplicationLogs.vue";
import CategoryManager from "@/components/sites/categories/CategoryManager.vue";
import AddSiteForm from "@/components/sites/import/AddSiteForm.vue";
import ImportResult from "@/components/sites/import/ImportResult.vue";
import SiteSearch from "@/components/sites/search/SiteSearch.vue";
import SitePreview from "@/components/sites/shared/SitePreview.vue";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import { useDialogMotion } from "@/features/panels/useDialogMotion";
import { useSitesStore } from "@/features/sites/store";
import { useSitePanelsStore } from "@/stores/sitePanels";
import "@/components/layout/dialogs/dialog-motion.css";

const { t } = useI18n();
const sites = useSitesStore();
const panels = useSitePanelsStore();
const { entry, onOpen, onClose } = useDialogMotion();
/** 关闭时留住当前面板，避免退场中的弹窗突然缩成空框。 */
const panel = computed<typeof panels.dialog>(previous => panels.dialog ?? previous ?? null);
/** 当前预览的站点。 */
const preview = computed(() => panel.value?.kind === "preview" ? sites.byId.get(panel.value.siteId) : undefined);

/** 在任一页面使用快捷键搜索。 */
useEventListener("keydown", event => {
  if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== "k") return;
  event.preventDefault();
  panels.showDialog("search");
});
</script>

<template>
  <DialogRoot :open="!!panels.dialog" @update:open="open => { if (!open) panels.dialog = null }">
    <DialogPortal>
      <DialogOverlay class="modal-shade" :data-entry="entry" />
      <DialogContent
        class="modal-panel" :data-entry="entry"
        :data-panel="panel?.kind" :class="{ 'snapshot-panel': preview }"
        @open-auto-focus="onOpen" @close-auto-focus="onClose"
      >
        <span v-if="entry" class="entry-face" aria-hidden="true">
          <Search v-if="entry === 'search'" />
          <CircleArrowUp v-else-if="entry === 'updates'" />
          <template v-else><Plus />{{ t("sites.add") }}</template>
        </span>
        <div class="modal-body">
          <ScrollArea class="modal-scroll" type="auto">
            <SiteSearch v-if="panel?.kind === 'search'" />
            <UpdateDialog v-else-if="panel?.kind === 'updates'" />
            <CategoryManager v-else-if="panel?.kind === 'categories'" />
            <ApplicationLogs v-else-if="panel?.kind === 'diagnostics'" />
            <AddSiteForm v-else-if="panel?.kind === 'add'" @add="panels.showImportResult" />
            <ImportResult
              v-else-if="panel?.kind === 'added'" :name="panel.name" :created="panel.created"
              @dismiss="panels.dialog = null"
            />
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
.modal-panel {
  position: fixed;
  inset: 50% auto auto 50%;
  translate: -50% -50%;
  border-radius: var(--dialog-radius);
  width: min(26rem, 92vw);
}
.modal-body { position: relative; border-radius: inherit; }
.modal-panel[data-entry="updates"] { width: min(29rem, 92vw); }
.modal-panel:is([data-panel="categories"], [data-panel="diagnostics"]) { width: min(37rem, 90vw); }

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
  border-radius: var(--radius);
  border: 1px solid var(--border);
  width: 100%;
  background: var(--background);
  font-weight: 400;
}
.modal-panel[data-panel="added"] { width: min(22rem, 92vw); }
.modal-panel[data-panel="added"] .modal-body > button { inset-block: 0; margin-block: auto; }
</style>
