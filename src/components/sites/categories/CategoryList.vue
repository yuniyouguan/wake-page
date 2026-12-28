<script setup lang="ts">
import { Plus } from "@lucide/vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import CategoryRow from "@/components/sites/categories/CategoryRow.vue";
import { usePointerOrder } from "@/composables/usePointerOrder";
import type { Category } from "@/features/categories/model";

const props = defineProps<{
  items: Category[];
  busy: boolean;
  reorder: (from: number, to: number) => Promise<void>;
}>();
defineEmits<{ edit: [item?: Category]; remove: [item: Category] }>();
const { t } = useI18n();
// 排序写入结束再归还键盘焦点，拖拽和上下移动走同一个入口。
const { moving, target, offset, begin, move } = usePointerOrder(props.reorder);
</script>

<template>
  <ul class="category-list">
    <CategoryRow
      v-for="(item, index) in items" :key="item.id" :item="item" :busy="busy"
      :first="index === 0" :last="index === items.length - 1" :data-order="index"
      :class="{ moving: moving === index, target: target === index }"
      :style="moving === index ? { translate: offset } : undefined"
      @pointerdown="!busy && begin($event, index)" @move="move(index, index + $event)"
      @edit="$emit('edit', item)" @remove="$emit('remove', item)"
    />
  </ul>
  <Button variant="outline" class="mt-3 w-full" :disabled="busy" @click="$emit('edit')">
    <Plus />{{ t("categories.add") }}
  </Button>
</template>

<style scoped>
.category-list .moving { position: relative; z-index: 1; box-shadow: var(--floating-shadow); background: var(--card); pointer-events: none; }
.category-list .target { outline: 1px solid var(--ring); }
</style>
