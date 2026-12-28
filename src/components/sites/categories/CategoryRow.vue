<script setup lang="ts">
import { ChevronDown, ChevronUp, GripVertical, Pencil, Trash2 } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import CategoryIcon from "@/components/sites/categories/CategoryIcon.vue";
import { categoryName, type Category } from "@/features/categories/model";

const props = defineProps<{ item: Category; first: boolean; last: boolean; busy: boolean }>();
defineEmits<{ edit: []; remove: []; move: [delta: -1 | 1] }>();
const { t } = useI18n();
const name = computed(() => categoryName(props.item));
</script>

<template>
  <li @keydown.alt.up.prevent="$emit('move', -1)" @keydown.alt.down.prevent="$emit('move', 1)">
    <GripVertical class="text-muted-foreground" />
    <CategoryIcon :item="item" />
    <span class="truncate flex-1">{{ name }}</span>
    <Button
      variant="ghost" size="icon" :aria-label="t('categories.up') + ' · ' + name"
      :disabled="busy || first" @click="$emit('move', -1)"
    ><ChevronUp /></Button>
    <Button
      variant="ghost" size="icon" :aria-label="t('categories.down') + ' · ' + name"
      :disabled="busy || last" @click="$emit('move', 1)"
    ><ChevronDown /></Button>
    <Button
      variant="ghost" size="icon" :aria-label="t('categories.edit') + ' · ' + name"
      :disabled="busy" @click="$emit('edit')"
    ><Pencil /></Button>
    <Button
      variant="ghost" size="icon" :aria-label="t('categories.remove') + ' · ' + name"
      :disabled="busy" @click="$emit('remove')"
    ><Trash2 /></Button>
  </li>
</template>

<style scoped>
li { display: flex; align-items: center; gap: 6px; padding: 6px; border-radius: var(--radius); touch-action: none; }
li:hover { background: var(--muted); cursor: grab; }
</style>
