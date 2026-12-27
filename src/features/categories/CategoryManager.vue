<script setup lang="ts">
/** @file 自定义分类的名称、图标、颜色和显示顺序。删除分类只解除网站关联。 */
import { invoke } from "@tauri-apps/api/core";
import { ChevronDown, ChevronUp, GripVertical, Pencil, Plus, Trash2 } from "@lucide/vue";
import { nextTick, ref, useTemplateRef } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { usePointerOrder } from "@/composables/usePointerOrder";
import CategoryIcon from "@/features/categories/CategoryIcon.vue";
import { categoryColors, categoryIcons, categoryName, type Category } from "@/features/categories/model";
import { desktop } from "@/lib/desktop";
import { explain } from "@/lib/issues";

/** 不包含虚拟的未分类选项。 */
const props = defineProps<{ items: Category[] }>();
/** 提交成功后由宿主刷新关联数据。 */
const emit = defineEmits<{ saved: [] }>();
/** 系统预设分类和操作文案。 */
const { t } = useI18n();
/** 保留未提交编辑，只有点击保存才更改用户数据。 */
const draft = ref<Pick<Category, "icon" | "color"> & { id?: string; name: string }>();
/** 准备解除关联的分类。 */
const removing = ref<Category>();
/** 数据库写入时阻止重复提交。 */
const busy = ref(false);
/** 保存失败保留输入。 */
const error = ref("");
/** 切换为编辑时把焦点交给名称。 */
const field = useTemplateRef("field");
/** 复用收藏的鼠标拖放和键盘调序。 */
const { moving, target, offset, begin, move } = usePointerOrder(reorder);

/** 编辑内置项时以当前本地化名称作为初始值。 */
async function edit(item?: Category) {
  error.value = "";
  draft.value = item
    ? { id: item.id, name: categoryName(item), icon: item.icon, color: item.color }
    : { name: "", icon: "folder", color: "blue" };
  await nextTick();
  field.value?.focus();
}

/** 各操作提交后复用同一份界面同步和失败反馈。 */
async function submit(command: "save_category" | "remove_category" | "reorder_categories", args: Record<string, unknown>) {
  if (busy.value) return;
  busy.value = true;
  try {
    await invoke(command, args);
    emit("saved");
    closeEditor();
  } catch (cause) {
    error.value = explain(cause);
  } finally {
    busy.value = false;
  }
}

/** 只写入用户松手时的完整顺序，不提交中间状态。 */
async function reorder(from: number, to: number) {
  if (from === to || !props.items[from] || !props.items[to]) return;
  const ids = props.items.map(item => item.id);
  const [id] = ids.splice(from, 1);
  ids.splice(to, 0, id);
  await submit("reorder_categories", { ids });
}

/** 放弃尚未提交的编辑或删除确认。 */
function closeEditor() {
  error.value = "";
  draft.value = undefined;
  removing.value = undefined;
}
</script>

<template>
  <p v-if="!desktop">{{ t("inspection.desktop") }}</p>
  <form v-else-if="draft" @submit.prevent="submit('save_category', { input: draft })">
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
      <Button type="button" variant="ghost" :disabled="busy" @click="closeEditor">{{ t("dialogs.cancel") }}</Button>
      <Button type="submit" :disabled="!draft.name || busy">{{ t("categories.save") }}</Button>
    </div>
  </form>
  <div v-else-if="removing">
    <p class="break-all">{{ t("categories.removeHint", { name: categoryName(removing) }) }}</p>
    <div class="mt-4 flex justify-end gap-2">
      <Button variant="ghost" :disabled="busy" @click="closeEditor">{{ t("dialogs.cancel") }}</Button>
      <Button variant="destructive" :disabled="busy" @click="submit('remove_category', { id: removing.id })">
        {{ t("categories.remove") }}
      </Button>
    </div>
  </div>
  <template v-else>
    <ul class="category-list">
      <li
        v-for="(item, index) in items" :key="item.id" :data-order="index"
        :class="{ moving: moving === index, target: target === index }" :style="{ translate: offset && moving === index ? offset : '' }"
        @pointerdown="!busy && begin($event, index)" @keydown.alt.up.prevent="move(index, index - 1)"
        @keydown.alt.down.prevent="move(index, index + 1)"
      >
        <GripVertical class="text-muted-foreground" />
        <CategoryIcon :item="item" />
        <span class="truncate flex-1">{{ categoryName(item) }}</span>
        <Button
          variant="ghost" size="icon" :aria-label="t('categories.up') + ' · ' + categoryName(item)"
          :disabled="busy || !index" @click="move(index, index - 1)"
        ><ChevronUp /></Button>
        <Button
          variant="ghost" size="icon" :aria-label="t('categories.down') + ' · ' + categoryName(item)"
          :disabled="busy || index === items.length - 1" @click="move(index, index + 1)"
        ><ChevronDown /></Button>
        <Button
          variant="ghost" size="icon" :aria-label="t('categories.edit') + ' · ' + categoryName(item)"
          :disabled="busy" @click="edit(item)"
        ><Pencil /></Button>
        <Button
          variant="ghost" size="icon" :aria-label="t('categories.remove') + ' · ' + categoryName(item)"
          :disabled="busy" @click="removing = item"
        ><Trash2 /></Button>
      </li>
    </ul>
    <Button variant="outline" class="mt-3 w-full" :disabled="busy" @click="edit()">
      <Plus />{{ t("categories.add") }}
    </Button>
  </template>
  <p v-if="error" role="alert" class="text-destructive">{{ error }}</p>
</template>

<style scoped>
.category-list li { display: flex; align-items: center; gap: 6px; padding: 6px; border-radius: .55rem; touch-action: none; }
.category-list li:hover { background: var(--muted); cursor: grab; }
.category-list .moving { position: relative; z-index: 1; box-shadow: var(--floating-shadow); background: var(--card); pointer-events: none; }
.category-list .target { outline: 1px solid var(--ring); }
.swatches { display: flex; gap: 8px; margin-top: 6px; flex-wrap: wrap; }
.swatches button { display: grid; place-items: center; width: 36px; height: 36px; border-radius: .55rem; background: var(--muted); }
.swatches button:hover { background: var(--hover); }
.swatches button[aria-pressed="true"] { box-shadow: 0 0 0 2px var(--primary); color: var(--highlight); }
.swatches span { width: 18px; height: 18px; border-radius: 50%; }
</style>
