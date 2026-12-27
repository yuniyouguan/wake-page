<script setup lang="ts">
/** @file 分类管理与应用诊断共用一个独立的轻量弹窗，关闭时保留原页面位置。 */
import { X } from "@lucide/vue";
import {
  DialogClose, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle,
} from "reka-ui";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import CategoryManager from "@/features/categories/CategoryManager.vue";
import ApplicationLogs from "@/features/diagnostics/ApplicationLogs.vue";
import { useSitesStore } from "@/features/sites/store";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 弹窗和抽屉之间互斥。 */
const panels = useSitePanelsStore();
/** 分类管理只接收分类记录，变更后由组合层重新加载。 */
const sites = useSitesStore();
/** 界面文案。 */
const { t } = useI18n();
/** 退场时保留最后的内容。 */
const panel = computed<typeof panels.utility>(previous => panels.utility ?? previous ?? null);
</script>

<template>
  <DialogRoot :open="!!panels.utility" @update:open="open => { if (!open) panels.utility = null }">
    <DialogPortal>
      <DialogOverlay class="modal-shade" />
      <DialogContent class="modal-panel utility">
        <div class="modal-body">
          <ScrollArea class="modal-scroll" type="auto">
            <DialogTitle>{{ t(panel === "categories" ? "categories.manage" : "logs.app") }}</DialogTitle>
            <DialogDescription class="mb-4">
              {{ t(panel === "categories" ? "categories.hint" : "logs.description") }}
            </DialogDescription>
            <CategoryManager v-if="panel === 'categories'" :items="sites.categories" @saved="sites.reload" />
            <ApplicationLogs v-else />
          </ScrollArea>
          <DialogClose as-child>
            <Button size="icon" variant="ghost" class="absolute right-4 top-4" :aria-label="t('app.close')"><X /></Button>
          </DialogClose>
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>

<style scoped>
.utility { width: min(37rem, 90vw); }
</style>
