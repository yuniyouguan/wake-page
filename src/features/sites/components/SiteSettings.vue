<script setup lang="ts">
/** @file 网站配置草稿。只有保存时才更新管理列表、统计入口与工作台。 */
import { Check, ChevronDown, ScanSearch, Trash2 } from "@lucide/vue";
import { DropdownMenuItem, RadioGroupItem, RadioGroupRoot } from "reka-ui";
import { computed, reactive, ref, toRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import AppMenu from "@/components/common/AppMenu.vue";
import SelectionPill from "@/components/common/SelectionPill.vue";
import { Button } from "@/components/ui/button";
import { useProjectInspection } from "@/features/sites/composables/useProjectInspection";
import { siteName } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import { categories, defaultCommands, type Site, type SiteSettingsDraft } from "@/features/sites/types";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 当前站点，表单不直接修改它。 */
const props = defineProps<{ site: Site }>();
/** 保存和移除交给网站库，表单只维护草稿。 */
const sites = useSitesStore();
/** 删除后退出当前管理抽屉。 */
const panels = useSitePanelsStore();
/** 字段和操作提示。 */
const { t } = useI18n();
/** 可修改的配置，不复制日志、快照或运行时间。 */
const { folder, category, port, command, openMode, type } = props.site;
/** 预填当前语言下的网站名。 */
const draft = reactive<SiteSettingsDraft>({ name: siteName(props.site), folder, category, port, command, openMode, type });
/** 检查只更新编辑草稿，保存后才应用到当前预览。 */
const { desktop, checking, error, inspect } = useProjectInspection(toRef(draft, "folder"));
/** 运行中不能修改服务类型、命令和端口。 */
const running = computed(() => !!props.site.startedAt);
/** 移除前在原处给出确认。 */
const confirming = ref(false);
/** 保存和识别在原处反馈结果。 */
const notice = ref("");
defineExpose({ notice, checking });
watch(draft, () => { notice.value = ""; }, { flush: "sync" });

/** 切换类型时只替换默认命令，保留手动输入的内容。 */
function selectType(value: Site["type"]) {
  if (draft.command === defaultCommands[draft.type]) draft.command = defaultCommands[value];
  draft.type = value;
}

/** 桌面端读取真实主页，只有浏览器保留示例项目的演示结果。 */
async function detect() {
  if (!desktop) {
    selectType(type);
    notice.value = t("detail.detected", { type });
    return;
  }
  notice.value = "";
  const site = await inspect();
  if (!site) return;
  selectType("HTML");
  if (!draft.name.trim()) draft.name = site.name;
  notice.value = t("inspection.found");
}

/** 仅在用户确认保存后将草稿交给网站库。 */
function save() {
  if (checking.value) return;
  sites.updateSettings(props.site.id, draft);
  notice.value = t("detail.saved");
}

/** 关闭抽屉并删除当前记录，退场期间仍显示原有内容。 */
function remove() {
  panels.drawer = null;
  sites.remove(props.site.id);
}
</script>

<template>
  <form id="edit-site" @submit.prevent="save">
    <fieldset>
      <legend>{{ t("detail.basic") }}</legend>
      <div class="pair">
        <label>{{ t("sites.name") }}<input v-model="draft.name" required pattern=".*\S.*" /></label>
        <div class="control">
          {{ t("sites.category") }}
          <AppMenu>
            <template #trigger>
              <button type="button" class="select-field" :aria-label="t('sites.category')">
                {{ t("categories." + draft.category) }}<ChevronDown />
              </button>
            </template>
            <DropdownMenuItem v-for="item in categories" :key="item" @select="draft.category = item">
              {{ t("categories." + item) }} <Check v-if="draft.category === item" class="ml-auto" />
            </DropdownMenuItem>
          </AppMenu>
        </div>
      </div>
      <label>{{ t("dialogs.folder") }}<input v-model="draft.folder" :readonly="checking" :aria-invalid="!!error" :placeholder="t('dialogs.folderExample')" /></label>
      <small v-if="error" role="alert" class="text-destructive">{{ error }}</small>
    </fieldset>

    <fieldset>
      <legend>{{ t("detail.launch") }}</legend>
      <div class="type-row">
        <RadioGroupRoot
          :model-value="draft.type" :disabled="running || checking" class="segments compact-tabs"
          orientation="horizontal" :aria-label="t('sites.type')"
        >
          <SelectionPill :value="draft.type" />
          <RadioGroupItem v-for="(_, item) in defaultCommands" :key="item" :value="item" @select="selectType(item)">
            {{ item }}
          </RadioGroupItem>
        </RadioGroupRoot>
        <Button variant="ghost" type="button" :disabled="running || checking || (desktop && !draft.folder.trim())" @click="detect">
          <ScanSearch data-icon="inline-start" /> {{ t(checking ? "inspection.checking" : "detail.detect") }}
        </Button>
      </div>
      <div class="pair">
        <label v-if="draft.type === 'HTML'">
          {{ t("detail.environment") }}<input :value="t('detail.builtin')" readonly />
        </label>
        <label v-else>
          {{ t("detail.command") }}
          <input v-model="draft.command" :disabled="running" required pattern=".*\S.*" />
        </label>
        <label>
          {{ t("sites.port") }}
          <input v-model.number="draft.port" type="number" min="1" max="65535" required :disabled="running" />
        </label>
      </div>
      <p v-if="running" class="subtle">{{ t("detail.stopHint") }}</p>
      <p v-else-if="site.failedPort" class="text-destructive">{{ t("sites.portBusy", { port: site.failedPort }) }}</p>
      <div class="control">
        {{ t("detail.openWith") }}
        <RadioGroupRoot v-model="draft.openMode" class="segments compact-tabs opening" orientation="horizontal" :aria-label="t('detail.openWith')">
          <SelectionPill :value="draft.openMode" />
          <RadioGroupItem v-for="mode in ['browser', 'window']" :key="mode" :value="mode">
            {{ t("detail." + mode) }}
          </RadioGroupItem>
        </RadioGroupRoot>
      </div>
    </fieldset>
  </form>

  <section class="manage">
    <h3>{{ t("detail.manage") }}</h3>
    <Button v-if="!confirming" variant="destructive" @click="confirming = true">
      <Trash2 data-icon="inline-start" /> {{ t("detail.remove") }}
    </Button>
    <div v-else class="confirmation">
      <p>{{ t("detail.removeHint", { name: siteName(site) }) }}</p>
      <Button variant="outline" @click="confirming = false">{{ t("dialogs.cancel") }}</Button>
      <Button variant="destructive" @click="remove">{{ t("detail.confirm") }}</Button>
    </div>
  </section>
</template>

<style scoped>
form, fieldset, label, .control { display: grid; gap: 12px; min-width: 0; }
form { gap: 20px; }
legend { font-size: 1rem; font-weight: 610; margin-bottom: 10px; }
label, .control { font-size: .89rem; gap: 6px; }
.pair { display: grid; gap: 12px; grid-template-columns: minmax(0, 1.6fr) minmax(0, 1fr); }
input, .select-field {
  background: var(--background);
  border: 1px solid var(--border);
  border-radius: .55rem;
  padding: 7px 10px;
  height: 34px;
  min-width: 0;
  width: 100%;
}
input:disabled, input:read-only { color: var(--muted-foreground); }
.type-row, .select-field, .manage { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
.type-row, .manage { flex-wrap: wrap; }
.compact-tabs button { padding-inline: 14px; min-height: 27px; }
.compact-tabs button:disabled { cursor: default; opacity: .65; }
.opening button { flex: 1; }
.manage { margin-top: 20px; padding-top: 16px; border-top: 1px solid var(--border); }
.confirmation { width: 100%; overflow-wrap: anywhere; }
.confirmation p { margin-block: 4px 12px; }
.confirmation button + button { margin-left: 8px; }
</style>
