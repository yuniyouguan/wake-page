<script setup lang="ts">
import { DialogDescription, DialogTitle } from "reka-ui";
import { ref, shallowRef } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import CategoryForm from "@/components/sites/categories/CategoryForm.vue";
import CategoryList from "@/components/sites/categories/CategoryList.vue";
import { categoryName, type Category, type CategoryDraft } from "@/features/categories/model";
import { useSitesStore } from "@/features/sites/store";
import { desktop } from "@/lib/desktop";
import { explain } from "@/lib/issues";

type Editor = { kind: "edit"; item?: Category } | { kind: "remove"; item: Category };

const sites = useSitesStore();
const { t } = useI18n();
const editor = shallowRef<Editor>();
const busy = ref(false);
const error = ref("");

function show(next?: Editor) {
  error.value = "";
  editor.value = next;
}

async function submit(action: () => Promise<void> | undefined) {
  if (busy.value) return;
  busy.value = true;
  try {
    await action();
    show();
  } catch (cause) {
    error.value = explain(cause);
  } finally {
    busy.value = false;
  }
}

function reorder(from: number, to: number) {
  return submit(() => sites.moveCategory(from, to));
}

function save(draft: CategoryDraft) {
  return submit(() => sites.saveCategory(draft));
}

function remove(id: string) {
  return submit(() => sites.removeCategory(id));
}
</script>

<template>
  <DialogTitle>{{ t("categories.manage") }}</DialogTitle>
  <DialogDescription class="mb-4">{{ t("categories.hint") }}</DialogDescription>
  <p v-if="!desktop">{{ t("inspection.desktop") }}</p>
  <CategoryForm
    v-else-if="editor?.kind === 'edit'" :item="editor.item" :busy="busy"
    @save="save" @cancel="show()"
  />
  <div v-else-if="editor?.kind === 'remove'">
    <p class="break-all">{{ t("categories.removeHint", { name: categoryName(editor.item) }) }}</p>
    <div class="mt-4 flex justify-end gap-2">
      <Button variant="ghost" :disabled="busy" @click="show()">{{ t("dialogs.cancel") }}</Button>
      <Button variant="destructive" :disabled="busy" @click="remove(editor.item.id)">
        {{ t("categories.remove") }}
      </Button>
    </div>
  </div>
  <CategoryList
    v-else :items="sites.categories" :busy="busy" :reorder="reorder"
    @edit="show({ kind: 'edit', item: $event })" @remove="show({ kind: 'remove', item: $event })"
  />
  <p v-if="error" role="alert" class="text-destructive">{{ error }}</p>
</template>
