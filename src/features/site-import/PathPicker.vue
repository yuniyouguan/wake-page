<script setup lang="ts">
/** @file 文件和目录保留各自的导入范围，默认选择目录以支持本地图片、样式和脚本。 */
import { FileCode2, FolderOpen } from "@lucide/vue";
import { useId } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import type { Project } from "@/features/site-import/useProjectInspection";

/** 用户选中的原始绝对路径。 */
const path = defineModel<string>({ required: true });
/** 识别或保存期间不允许替换路径。 */
defineProps<{ disabled?: boolean }>();
/** 文件选择由宿主表单控制并自动触发识别。 */
defineEmits<{ choose: [kind: Project["scope"]] }>();
/** 界面文案。 */
const { t } = useI18n();
/** 添加与修改共享字段但拥有不同的控件标识。 */
const field = useId();
</script>

<template>
  <div class="flex flex-col gap-2">
    <label :for="field">{{ t("inspection.path") }}</label>
    <input
      :id="field" v-model.trim="path" :title="path" required :readonly="disabled"
      :placeholder="t('inspection.placeholder')" autocomplete="off" spellcheck="false"
    />
    <div class="flex gap-2">
      <Button variant="outline" type="button" class="flex-1" :disabled="disabled" @click="$emit('choose', 'directory')">
        <FolderOpen />{{ t("inspection.folder") }}
      </Button>
      <Button variant="outline" type="button" class="flex-1" :disabled="disabled" @click="$emit('choose', 'file')">
        <FileCode2 />{{ t("inspection.browse") }}
      </Button>
    </div>
  </div>
</template>
