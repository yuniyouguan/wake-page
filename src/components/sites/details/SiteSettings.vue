<script setup lang="ts">
/** @file 配置草稿不受日志、运行状态和封面刷新影响。更改位置或端口必须先停机。 */
import { ref, computed } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import CategorySelect from "@/components/sites/categories/CategorySelect.vue";
import PathPicker from "@/components/sites/shared/PathPicker.vue";
import { useProjectInspection } from "@/features/sites/composables/useProjectInspection";
import { sitePath } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";
import { explain } from "@/lib/issues";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 进入配置页时以当前记录初始化草稿。 */
const props = defineProps<{ site: Site }>();
/** 界面翻译。 */
const { t } = useI18n();
/** 提交配置或移除时保留其他网站。 */
const sites = useSitesStore();
/** 移除成功后关闭抽屉。 */
const panels = useSitePanelsStore();
/** 用户编写的显示名。 */
const name = ref(props.site.name);
/** 当前分类。 */
const category = ref(props.site.category);
/** 服务固定端口。 */
const port = ref(props.site.service.port);
/** 本次重新选择的文件或文件夹。 */
const path = ref(sitePath(props.site));
/** 仅主动重新定位才改变访问范围。 */
const relocated = computed(() => path.value !== sitePath(props.site));
/** 未改动位置时，即使源文件被移动也允许保存名称与分类。 */
const { project, checking, error, inspect } = useProjectInspection(path);
/** 明确确认后才移除网站与历史。 */
const confirming = ref(false);
/** 提交期间防止重复保存。 */
const saving = ref(false);
/** 运行期间只允许修改展示信息。 */
const locked = computed(() => !["stopped", "failed"].includes(props.site.live.status));
/** 结果显示在固定操作栏。 */
const notice = ref("");
/** 抽屉底部按钮和表单共用的禁用状态。 */
const busy = computed(() => saving.value || checking.value);

/** 删除需要显式确认。两种写入共用等待状态和保留草稿的错误提示。 */
async function submit(action: "save" | "remove") {
  notice.value = "";
  saving.value = true;
  try {
    if (action === "remove") {
      await sites.remove(props.site.id);
      panels.drawer = null;
      return;
    }
    await sites.updateSettings({
      id: props.site.id, name: name.value, category: category.value,
      port: port.value !== props.site.service.port ? port.value : undefined,
      path: relocated.value ? path.value : undefined,
    });
    error.value = "";
    notice.value = t("detail.saved");
  } catch (cause) {
    error.value = explain(cause);
  } finally {
    saving.value = false;
  }
}

defineExpose({ busy: computed(() => busy.value || confirming.value), notice });
</script>

<template>
  <form id="edit-site" @submit.prevent="submit('save')" @input="notice = ''">
    <fieldset :disabled="busy || confirming">
      <legend>{{ t("detail.basic") }}</legend>
      <label>
        {{ t("sites.name") }}
        <input v-model.trim="name" required />
      </label>
      <div class="control">
        <span>{{ t("sites.category") }}</span>
        <CategorySelect v-model="category" :items="sites.choices" @update:model-value="notice = ''" />
      </div>
    </fieldset>
    <fieldset :disabled="busy || confirming || locked">
      <legend>{{ t("detail.launch") }}</legend>
      <p v-if="locked" class="subtle">{{ t("detail.stopHint") }}</p>
      <PathPicker v-model="path" :disabled="locked || checking || saving" @choose="inspect" />
      <div class="flex items-center justify-between gap-2">
        <span class="subtle break-all" v-if="project">{{ project.entry }} · {{ t("inspection." + project.scope) }}</span>
        <span v-else class="subtle">{{ t("inspection." + site.service.scope) }}</span>
        <button class="text-action shrink-0" type="button" :disabled="checking || !path" @click="inspect()">
          {{ t(checking ? "inspection.checking" : "detail.detect") }}
        </button>
      </div>
      <label>
        {{ t("sites.port") }}
        <input v-model.number="port" type="number" min="1" max="65535" required />
      </label>
    </fieldset>
  </form>
  <p v-if="error" role="alert" class="mt-3 text-destructive">{{ error }}</p>
  <div class="manage">
    <h3>{{ t("detail.manage") }}</h3>
    <Button v-if="!confirming" variant="outline" class="text-destructive" :disabled="busy" @click="confirming = true">
      {{ t("detail.remove") }}
    </Button>
    <div v-else class="confirmation">
      <p>{{ t("detail.removeHint", { name: site.name }) }}</p>
      <Button variant="ghost" :disabled="busy" @click="confirming = false">{{ t("dialogs.cancel") }}</Button>
      <Button variant="destructive" :disabled="busy" @click="submit('remove')">{{ t("detail.confirm") }}</Button>
    </div>
  </div>
</template>

<style scoped>
form, fieldset, label, .control { display: grid; gap: 12px; min-width: 0; }
form { gap: 20px; }
legend { font-size: 1rem; font-weight: 610; margin-bottom: 10px; }
label, .control, form :deep(label) { font-size: .89rem; gap: 6px; }
form :deep(input) {
  background: var(--background);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 7px 10px;
  height: 36px;
  min-width: 0;
  width: 100%;
}
form :deep(input:disabled), form :deep(input:read-only) { color: var(--muted-foreground); }
.manage {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
  margin-top: 20px;
  padding-top: 16px;
  border-top: 1px solid var(--border);
}
.confirmation { width: 100%; overflow-wrap: anywhere; }
.confirmation p { margin-block: 4px 12px; }
.confirmation button + button { margin-left: 8px; }
</style>
