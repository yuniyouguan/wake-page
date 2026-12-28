<script setup lang="ts">
import { ArrowDownWideNarrow, Check, ChevronDown } from "@lucide/vue";
import { DropdownMenuItem } from "reka-ui";
import { useI18n } from "vue-i18n";
import AppMenu from "@/components/common/AppMenu.vue";
import { siteOrders, type SiteOrder } from "@/features/sites/composables/useSiteFilters";

const order = defineModel<SiteOrder>({ required: true });
const { t } = useI18n();
</script>

<template>
  <AppMenu>
    <template #trigger>
      <button class="text-action sort" :title="t('sites.sort')" :aria-label="t('sites.sort') + ' · ' + t('sites.' + order)">
        <ArrowDownWideNarrow /><span>{{ t("sites." + order) }}</span><ChevronDown />
      </button>
    </template>
    <DropdownMenuItem v-for="item in siteOrders" :key="item" @select="order = item">
      {{ t("sites." + item) }} <Check v-if="order === item" class="ml-auto" />
    </DropdownMenuItem>
  </AppMenu>
</template>

<style scoped>
.sort svg:first-child { display: none; }
@media (max-width: 760px) {
  .sort { font-size: .88rem; }
  .sort svg:first-child { display: block; rotate: none; }
  .sort span, .sort svg:last-child { display: none; }
}
</style>
