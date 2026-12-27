<script setup lang="ts">
/** @file 桌面端先真实检测静态入口，再按用户选择加入当前预览。浏览器保留演示表单。 */
import { CircleCheck, FolderOpen } from "@lucide/vue";
import { DialogClose, DialogDescription, DialogTitle } from "reka-ui";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { useProjectInspection } from "@/features/sites/composables/useProjectInspection";

/** 由外层弹窗处理会话预览和完成动效。 */
const emit = defineEmits<{
  /** 当前显示名称和网站根目录。 */
  add: [name: string, folder: string];
}>();
/** 用户当前语言与可用的错误文案。 */
const { t } = useI18n();
/** 允许用户直接输入目录或选择主页文件。 */
const folder = ref("");
/** 与详情配置共用静态检查，浏览器预览仍允许手动填写。 */
const { desktop, project, checking, error, inspect } = useProjectInspection(folder);
/** 手填名称优先，未编辑时自动跟随入口变化。 */
const enteredName = ref<string>();
/** 不将自动建议写回用户输入，切换路径时可以重新建议。 */
const name = computed({
  get: () => enteredName.value ?? project.value?.name ?? "",
  set: (value: string) => { enteredName.value = value; },
});
/** 先展示一次识别结果，再由用户决定是否加入预览。 */
const needsCheck = computed(() => desktop && !project.value);
/** 根据当前步骤给出准确的操作名称。 */
const submitLabel = computed(() => {
  if (!desktop) return "sites.add";
  if (checking.value) return "inspection.checking";
  return needsCheck.value ? "inspection.check" : "inspection.add";
});

/** 点击检测仅识别项目，第二次明确提交才写入演示列表。 */
function submit() {
  if (checking.value) return;
  if (needsCheck.value) {
    if (folder.value) void inspect();
  } else if (name.value) {
    emit("add", name.value, folder.value);
  }
}
</script>

<template>
  <DialogTitle>{{ t("sites.add") }}</DialogTitle>
  <DialogDescription>{{ t(desktop ? "inspection.hint" : "dialogs.addHint") }}</DialogDescription>
  <form @submit.prevent="submit">
    <div v-if="desktop" class="flex flex-col gap-2">
      <label for="static-site-path">{{ t("inspection.path") }}</label>
      <div class="flex items-center gap-2">
        <input
          id="static-site-path" v-model.trim="folder" :title="folder" class="min-w-0" required
          :placeholder="t('inspection.placeholder')" :readonly="checking"
          :aria-invalid="!!error" :aria-describedby="error || project ? 'inspection-result' : undefined"
        />
        <Button
          variant="outline" size="icon-lg" type="button" :aria-label="t('inspection.browse')"
          :title="t('inspection.browse')" :disabled="checking" @click="inspect(true)"
        >
          <FolderOpen />
        </Button>
      </div>
      <small v-if="error" id="inspection-result" role="alert" class="text-destructive">
        {{ error }}
      </small>
      <small v-else-if="project" id="inspection-result" role="status" class="flex items-center gap-1 text-muted-foreground">
        <CircleCheck class="text-primary" /> {{ t("inspection.found") }}
      </small>
    </div>
    <label>
      {{ t("sites.name") }}
      <input v-model.trim="name" :placeholder="t('dialogs.nameExample')" :required="!needsCheck" />
    </label>
    <label v-if="!desktop">
      {{ t("dialogs.folder") }}
      <input v-model.trim="folder" :placeholder="t('dialogs.folderExample')" />
    </label>
    <div class="flex justify-end gap-2">
      <DialogClose as-child>
        <Button variant="ghost" type="button">{{ t("dialogs.cancel") }}</Button>
      </DialogClose>
      <Button :disabled="checking || (needsCheck ? !folder : !name)" type="submit">
        {{ t(submitLabel) }}
      </Button>
    </div>
  </form>
</template>
