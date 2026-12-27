<script setup lang="ts">
/** @file 自定义分类的名称、图标、颜色和显示顺序。删除分类只解除网站关联。 */
import { ChevronDown, ChevronUp, GripVertical, Pencil, Plus, Trash2 } from "@lucide/vue";
import { nextTick, ref, useTemplateRef } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { usePointerOrder } from "@/composables/usePointerOrder";
import CategoryIcon from "@/features/categories/CategoryIcon.vue";
import { categoryColors, categoryIcons, categoryName, type Category, type CategoryDraft } from "@/features/categories/model";
import { useSitesStore } from "@/features/sites/store";
import { desktop } from "@/lib/desktop";
import { explain } from "@/lib/issues";

/** 所有分类操作同步到网站库，弹窗只维护编辑状态。 */
const sites = useSitesStore();
/** 系统预设分类和操作文案。 */
const { t } = useI18n();
/** 保留未提交编辑，只有点击保存才更改用户数据。 */
const draft = ref<CategoryDraft>();
/** 准备解除关联的分类。 */
const removing = ref<Category>();
/** 数据库写入时阻止重复提交。 */
const busy = ref(false);
/** 保存失败保留输入。 */
const error = ref("");
/** 切换为编辑时把焦点交给名称。 */
const field = useTemplateRef("field");
/** 复用收藏的鼠标拖放和键盘调序。 */
const { moving, target, offset, begin, move } = usePointerOrder((from, to) =>
  submit(() => sites.moveCategory(from, to)),
);

/** 编辑内置项时以当前本地化名称作为初始值。 */
async function edit(item?: Category) {
  error.value = "";
  draft.value = item
    ? { id: item.id, name: categoryName(item), icon: item.icon, color: item.color }
    : { name: "", icon: "folder", color: "blue" };
  await nextTick();
  field.value?.focus();
}

/** 提交成功再收起编辑器，保存失败保留草稿。 */
async function submit(action: () => Promise<void> | undefined) {
  if (busy.value) return;
  busy.value = true;
  try {
    await action();
    closeEditor();
  } catch (cause) {
    error.value = explain(cause);
  } finally {
    busy.value = false;
  }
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
  <form v-else-if="draft" @submit.prevent="submit(() => sites.saveCategory(draft!))">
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
      <Button variant="destructive" :disabled="busy" @click="submit(() => sites.removeCategory(removing!.id))">
        {{ t("categories.remove") }}
      </Button>
    </div>
  </div>
  <template v-else>
    <ul class="category-list">
      <li
        v-for="(item, index) in sites.categories" :key="item.id" :data-order="index"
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
          :disabled="busy || index === sites.categories.length - 1" @click="move(index, index + 1)"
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
