<script setup lang="ts">
/** @file 检查项目后展示即将保存的名称、范围、分类和端口，只有明确提交才登记。 */
import { CircleCheck } from "@lucide/vue";
import { DialogClose, DialogDescription, DialogTitle } from "reka-ui";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import CategorySelect from "@/components/sites/categories/CategorySelect.vue";
import PathPicker from "@/components/sites/shared/PathPicker.vue";
import { useProjectInspection } from "@/features/sites/composables/useProjectInspection";
import { useSitesStore } from "@/features/sites/store";
import type { Imported } from "@/features/sites/types";
import { desktop } from "@/lib/desktop";
import { explain } from "@/lib/issues";

/** 提交成功后由外层面板处理完成动效。 */
const emit = defineEmits<{ add: [saved: Imported] }>();
/** 当前语言。 */
const { t } = useI18n();
/** 分类和原生网站库。 */
const sites = useSitesStore();
/** 保留用户选择的路径。 */
const path = ref("");
/** 检测与登记分开，避免读文件时意外导入。 */
const { project, checking, error, inspect } = useProjectInspection(path);
/** 用户输入的名称优先于建议值。 */
const enteredName = ref<string>();
/** 空白时沿用项目标题。 */
const name = computed({
  get: () => enteredName.value ?? project.value?.name ?? "",
  set: (value: string) => { enteredName.value = value; },
});
/** 未选分类时采用项目建议，失效的建议回到未分类。 */
const selected = ref<string>();
/** 可直接修改的实际分类。 */
const category = computed({
  get: () => selected.value ?? sites.category(project.value?.category ?? "other").id,
  set: (value: string) => { selected.value = value; },
});
/** 留空时让系统分配端口。 */
const port = ref("");
/** 新登记的网站默认只绑定本机，用户明确开启后才允许局域网连接。 */
const allowLan = ref(false);
/** 登记过程中禁用重复操作。 */
const saving = ref(false);
/** 等待期间保持输入并明确当前阶段。 */
const submitLabel = computed(() => {
  if (checking.value) return "inspection.checking";
  if (saving.value) return "inspection.saving";
  return project.value ? "inspection.add" : "inspection.check";
});

/** 粘贴路径后先检查确认，失败保留全部输入。 */
async function submit() {
  if (checking.value || saving.value) return;
  if (!project.value) {
    await inspect();
    return;
  }
  saving.value = true;
  try {
    const result = await sites.add({
      path: path.value, name: name.value, category: category.value,
      port: port.value ? Number(port.value) : undefined,
      allowLan: allowLan.value,
    });
    emit("add", result);
  } catch (cause) {
    error.value = explain(cause);
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <DialogTitle>{{ t("sites.add") }}</DialogTitle>
  <DialogDescription>{{ t(desktop ? "inspection.hint" : "inspection.desktop") }}</DialogDescription>
  <form v-if="desktop" @submit.prevent="submit">
    <PathPicker v-model="path" :disabled="checking || saving" @choose="inspect" />
    <template v-if="project">
      <small role="status" class="flex items-start gap-1 text-muted-foreground">
        <CircleCheck class="text-primary" />
        <span class="break-all">{{ project.entry }} · {{ t("inspection." + project.scope) }}</span>
      </small>
      <label>
        {{ t("sites.name") }}
        <input v-model.trim="name" required :readonly="saving" />
      </label>
      <div class="grid grid-cols-[minmax(0,1fr)_7rem] gap-3">
        <div class="flex min-w-0 flex-col gap-2">
          <span class="text-[.92rem] font-medium">{{ t("sites.category") }}</span>
          <CategorySelect v-model="category" :items="sites.choices" />
        </div>
        <label>
          {{ t("sites.port") }}
          <input v-model="port" type="number" min="1" max="65535" :placeholder="t('inspection.auto')" :readonly="saving" />
        </label>
      </div>
      <div class="lan-access">
        <div>
          <strong>{{ t("detail.lanAccess") }}</strong>
          <small id="add-lan-access-hint">{{ t("detail.lanAccessHint") }}</small>
        </div>
        <Switch v-model="allowLan" aria-describedby="add-lan-access-hint" :disabled="saving" />
      </div>
    </template>
    <small v-if="error" role="alert" class="text-destructive">{{ error }}</small>
    <div class="flex justify-end gap-2">
      <DialogClose as-child>
        <Button variant="ghost" type="button" :disabled="saving">{{ t("dialogs.cancel") }}</Button>
      </DialogClose>
      <Button :disabled="checking || saving || !path || (project && !name)" type="submit">
        {{ t(submitLabel) }}
      </Button>
    </div>
  </form>
</template>

<style scoped>
.lan-access { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.lan-access > div { display: grid; gap: 3px; min-width: 0; }
.lan-access strong { font-size: .89rem; font-weight: 500; }
.lan-access small { color: var(--muted-foreground); font-size: .82rem; line-height: 1.4; }
</style>
