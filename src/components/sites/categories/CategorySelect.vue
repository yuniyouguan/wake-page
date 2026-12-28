<script setup lang="ts">
/** @file 添加、配置和网站库筛选共用分类选择器，仅筛选入口允许选择全部。 */
import { Check, ChevronDown, Settings2 } from "@lucide/vue";
import { DropdownMenuItem, DropdownMenuSeparator } from "reka-ui";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import AppMenu from "@/components/common/AppMenu.vue";
import CategoryIcon from "@/components/sites/categories/CategoryIcon.vue";
import { categoryName, type Category } from "@/features/categories/model";

/** 当前选中的分类标识。 */
const category = defineModel<string>({ required: true });
/** 由网站库提供实际选项，分类组件不反向读取网站 Store。 */
const props = defineProps<{ items: Category[]; filter?: boolean }>();
/** 主页面可直接进入分类管理。 */
defineEmits<{ manage: [] }>();
/** 系统分类和操作的翻译。 */
const { t } = useI18n();
/** 没有选中具体分类时显示筛选入口。 */
const current = computed(() => props.items.find(item => item.id === category.value));
</script>

<template>
  <AppMenu :align="filter ? 'end' : 'start'">
    <template #trigger>
      <button
        type="button" class="text-action category-select" :class="{ field: !filter, selected: filter && current }"
        :data-dialog-trigger="filter ? 'categories' : undefined"
        :aria-label="t('sites.category') + ' · ' + (current ? categoryName(current) : t('categories.all'))"
      >
        <CategoryIcon v-if="current" :item="current" />
        <span class="truncate">{{ current ? categoryName(current) : t("categories.all") }}</span>
        <ChevronDown />
      </button>
    </template>
    <DropdownMenuItem v-if="filter" @select="category = 'all'">
      {{ t("categories.all") }} <Check v-if="!current" class="ml-auto" />
    </DropdownMenuItem>
    <DropdownMenuItem v-for="item in items" :key="item.id" @select="category = item.id">
      <CategoryIcon :item="item" />
      <span class="max-w-48 truncate">{{ categoryName(item) }}</span>
      <Check v-if="category === item.id" class="ml-auto" />
    </DropdownMenuItem>
    <template v-if="filter">
      <DropdownMenuSeparator />
      <DropdownMenuItem @select="$emit('manage')"><Settings2 />{{ t("categories.manage") }}</DropdownMenuItem>
    </template>
  </AppMenu>
</template>

<style scoped>
.category-select { max-width: 13rem; }
.category-select.field {
  width: 100%;
  max-width: 100%;
  height: 2.65rem;
  padding: 0 .7rem;
  background: var(--background);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  color: var(--foreground);
  font-weight: 400;
  justify-content: flex-start;
}
.category-select.field > svg { margin-left: auto; }
.category-select .site-icon, [role="menuitem"] .site-icon { width: 1.32rem; height: 1.32rem; border-radius: var(--small-radius); }
@media (max-width: 800px) { .category-select:not(.field) { max-width: 11rem; } }
</style>
