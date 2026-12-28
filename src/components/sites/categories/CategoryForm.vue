<script setup lang="ts">
import { onMounted, ref, useTemplateRef } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import CategoryIcon from "@/components/sites/categories/CategoryIcon.vue";
import { categoryColors, categoryIcons } from "@/features/categories/appearance";
import { categoryName, type Category, type CategoryDraft } from "@/features/categories/model";

const props = defineProps<{ item?: Category; busy: boolean }>();
defineEmits<{ save: [draft: CategoryDraft]; cancel: [] }>();
const { t } = useI18n();
const field = useTemplateRef<HTMLInputElement>("field");
const { item } = props;
const draft = ref<CategoryDraft>(item
  ? { id: item.id, name: categoryName(item), icon: item.icon, color: item.color }
  : { name: "", icon: "folder", color: "blue" });

onMounted(() => field.value?.focus());
</script>

<template>
  <form @submit.prevent="$emit('save', draft)">
    <label>
      {{ t("categories.name") }}
      <input v-model.trim="draft.name" ref="field" required :disabled="busy" />
    </label>
    <fieldset>
      <legend>{{ t("categories.icon") }}</legend>
      <div class="swatches">
        <button
          v-for="(icon, key) in categoryIcons" :key="key" type="button"
          :aria-label="t('categoryStyles.' + key)" :aria-pressed="draft.icon === key" @click="draft.icon = key"
        >
          <component :is="icon" />
        </button>
      </div>
    </fieldset>
    <fieldset>
      <legend>{{ t("categories.color") }}</legend>
      <div class="swatches">
        <button
          v-for="(color, key) in categoryColors" :key="key" type="button"
          :aria-label="t('categoryStyles.' + key)" :aria-pressed="draft.color === key" @click="draft.color = key"
        >
          <span :style="{ background: color }" />
        </button>
      </div>
    </fieldset>
    <div class="flex items-center gap-2">
      <CategoryIcon :item="draft" />
      <span class="truncate mr-auto">{{ draft.name || t("categories.name") }}</span>
      <Button type="button" variant="ghost" :disabled="busy" @click="$emit('cancel')">{{ t("dialogs.cancel") }}</Button>
      <Button type="submit" :disabled="!draft.name || busy">{{ t("categories.save") }}</Button>
    </div>
  </form>
</template>

<style scoped>
.swatches { display: flex; gap: 8px; margin-top: 6px; flex-wrap: wrap; }
.swatches button { display: grid; place-items: center; width: 36px; height: 36px; border-radius: var(--radius); background: var(--muted); }
.swatches button:hover { background: var(--hover); }
.swatches button[aria-pressed="true"] { box-shadow: 0 0 0 2px var(--primary); color: var(--highlight); }
.swatches span { width: 18px; height: 18px; border-radius: 50%; corner-shape: round; }
</style>
