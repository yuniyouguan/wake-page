<script setup lang="ts">
/** @file 两个主页面右上角的添加入口。 */
import { Plus } from "@lucide/vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 添加入口文案。 */
const { t } = useI18n();
/** 两个页面共享添加表单。 */
const panels = useSitePanelsStore();
</script>

<template>
  <Button size="lg" class="add-site" data-dialog-trigger="add" @click="panels.showDialog('add')">
    <Plus data-icon="inline-start" />{{ t("sites.add") }}
  </Button>
</template>

<style scoped>
.add-site {
  min-width: 7.1rem;
  height: 32px;
  border-radius: var(--radius);
  gap: 4px;
  font-size: .93rem;
  font-weight: 500;
  box-shadow: inset 0 1px 0 #ffffff26, 0 2px 4px #193fbd16;
}
.add-site:hover { background-color: color-mix(in srgb, var(--primary), white 9%); }
.add-site svg { width: 1.12rem; height: 1.12rem; transition: rotate var(--motion-panel) var(--ease-out-soft); }
.add-site:hover svg { rotate: 90deg; }
</style>
