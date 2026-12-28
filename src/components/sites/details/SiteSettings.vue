<script setup lang="ts">
/** @file 配置草稿不受日志、运行状态和封面刷新影响。网络配置变更由应用层协调短暂停止与恢复。 */
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import {
  AlertDialogContent, AlertDialogDescription, AlertDialogOverlay, AlertDialogPortal,
  AlertDialogRoot, AlertDialogTitle,
} from "reka-ui";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import CategorySelect from "@/components/sites/categories/CategorySelect.vue";
import PathPicker from "@/components/sites/shared/PathPicker.vue";
import { useProjectInspection } from "@/features/sites/composables/useProjectInspection";
import { sitePath } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import type { Site, SiteServiceOptions } from "@/features/sites/types";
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
/** 关闭时只绑定回环地址，开启后绑定 0.0.0.0。 */
const allowLan = ref(props.site.service.allowLan);
/** 已写入原生端的监听范围，用于区分停止状态下的表单草稿。 */
const persistedAllowLan = ref(props.site.service.allowLan);
const headerTimeoutSeconds = ref(props.site.service.headerTimeoutSeconds);
const persistedHeaderTimeoutSeconds = ref(props.site.service.headerTimeoutSeconds);
const maxConnections = ref(props.site.service.maxConnections);
const persistedMaxConnections = ref(props.site.service.maxConnections);
const maxConnectionsPerPeer = ref(props.site.service.maxConnectionsPerPeer);
const persistedMaxConnectionsPerPeer = ref(props.site.service.maxConnectionsPerPeer);
/** 本次重新选择的文件或文件夹。 */
const path = ref(sitePath(props.site));
/** 仅主动重新定位才改变访问范围。 */
const relocated = computed(() => path.value !== sitePath(props.site));
/** 未改动位置时，即使源文件被移动也允许保存名称与分类。 */
const { project, checking, error, inspect } = useProjectInspection(path);
/** 明确确认后才移除网站与历史。 */
const confirming = ref(false);
/** 运行中切换网络配置前等待用户确认的目标值。 */
const pendingNetworkOptions = ref<SiteServiceOptions | null>(null);
const networkDialogOpen = ref(false);
const networkError = ref("");
/** 提交期间防止重复保存。 */
const saving = ref(false);
/** 运行期间只允许修改展示信息。 */
const locked = computed(() => !["stopped", "failed"].includes(props.site.live.status));
/** 结果显示在固定操作栏。 */
const notice = ref("");
/** 抽屉底部按钮和表单共用的禁用状态。 */
const busy = computed(() => saving.value || checking.value);

const networkOptions = computed<SiteServiceOptions>(() => ({
  allowLan: allowLan.value,
  headerTimeoutSeconds: headerTimeoutSeconds.value,
  maxConnections: maxConnections.value,
  maxConnectionsPerPeer: maxConnectionsPerPeer.value,
}));
const allowLanChanged = computed(() => allowLan.value !== persistedAllowLan.value);
const headerTimeoutChanged = computed(() => headerTimeoutSeconds.value !== persistedHeaderTimeoutSeconds.value);
const maxConnectionsChanged = computed(() => maxConnections.value !== persistedMaxConnections.value);
const maxConnectionsPerPeerChanged = computed(() => maxConnectionsPerPeer.value !== persistedMaxConnectionsPerPeer.value);
const networkChanged = computed(() =>
  allowLanChanged.value
  || headerTimeoutChanged.value
  || maxConnectionsChanged.value
  || maxConnectionsPerPeerChanged.value,
);

/** MCP 或其他窗口写入后更新基线，没有本地草稿时同步开关显示。 */
watch(() => props.site.service.allowLan, value => {
  const hasLocalDraft = allowLanChanged.value;
  persistedAllowLan.value = value;
  if (!hasLocalDraft) allowLan.value = value;
});
watch(() => props.site.service.headerTimeoutSeconds, value => {
  const hasLocalDraft = headerTimeoutChanged.value;
  persistedHeaderTimeoutSeconds.value = value;
  if (!hasLocalDraft) headerTimeoutSeconds.value = value;
});
watch(() => props.site.service.maxConnections, value => {
  const hasLocalDraft = maxConnectionsChanged.value;
  persistedMaxConnections.value = value;
  if (!hasLocalDraft) maxConnections.value = value;
});
watch(() => props.site.service.maxConnectionsPerPeer, value => {
  const hasLocalDraft = maxConnectionsPerPeerChanged.value;
  persistedMaxConnectionsPerPeer.value = value;
  if (!hasLocalDraft) maxConnectionsPerPeer.value = value;
});

/** 停止状态沿用保存按钮，运行状态在确认后立即重启并提交。 */
function cancelNetworkChange() {
  networkDialogOpen.value = false;
  pendingNetworkOptions.value = null;
  networkError.value = "";
}

async function confirmNetworkChange() {
  const options = pendingNetworkOptions.value;
  if (options === null) return;
  saving.value = true;
  networkError.value = "";
  try {
    await sites.updateSettings({
      id: props.site.id,
      name: name.value,
      category: category.value,
    });
    await sites.setAccess(props.site.id, options);
    allowLan.value = options.allowLan;
    persistedAllowLan.value = options.allowLan;
    headerTimeoutSeconds.value = options.headerTimeoutSeconds;
    persistedHeaderTimeoutSeconds.value = options.headerTimeoutSeconds;
    maxConnections.value = options.maxConnections;
    persistedMaxConnections.value = options.maxConnections;
    maxConnectionsPerPeer.value = options.maxConnectionsPerPeer;
    persistedMaxConnectionsPerPeer.value = options.maxConnectionsPerPeer;
    networkDialogOpen.value = false;
    pendingNetworkOptions.value = null;
    notice.value = t("detail.saved");
  } catch (cause) {
    networkError.value = explain(cause);
  } finally {
    saving.value = false;
  }
}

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
    if (locked.value && networkChanged.value) {
      pendingNetworkOptions.value = networkOptions.value;
      networkError.value = "";
      networkDialogOpen.value = true;
      return;
    }
    await sites.updateSettings({
      id: props.site.id, name: name.value, category: category.value,
      port: port.value !== props.site.service.port ? port.value : undefined,
      path: relocated.value ? path.value : undefined,
      allowLan: allowLan.value !== persistedAllowLan.value ? allowLan.value : undefined,
      headerTimeoutSeconds: headerTimeoutSeconds.value !== persistedHeaderTimeoutSeconds.value
        ? headerTimeoutSeconds.value : undefined,
      maxConnections: maxConnections.value !== persistedMaxConnections.value
        ? maxConnections.value : undefined,
      maxConnectionsPerPeer: maxConnectionsPerPeer.value !== persistedMaxConnectionsPerPeer.value
        ? maxConnectionsPerPeer.value : undefined,
    });
    persistedAllowLan.value = allowLan.value;
    persistedHeaderTimeoutSeconds.value = headerTimeoutSeconds.value;
    persistedMaxConnections.value = maxConnections.value;
    persistedMaxConnectionsPerPeer.value = maxConnectionsPerPeer.value;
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
    <fieldset :disabled="busy || confirming">
      <legend>{{ t("detail.launch") }}</legend>
      <p v-if="locked" class="subtle">{{ t("detail.stopHint") }}</p>
      <PathPicker v-model="path" :disabled="locked || checking || saving" @choose="inspect" />
      <div class="flex items-center justify-between gap-2">
        <span class="subtle break-all" v-if="project">{{ project.entry }} · {{ t("inspection." + project.scope) }}</span>
        <span v-else class="subtle">{{ t("inspection." + site.service.scope) }}</span>
        <button class="text-action shrink-0" type="button" :disabled="locked || checking || !path" @click="inspect()">
          {{ t(checking ? "inspection.checking" : "detail.detect") }}
        </button>
      </div>
      <label>
        {{ t("sites.port") }}
        <input v-model.number="port" :disabled="locked" type="number" min="1" max="65535" required />
      </label>
      <div class="lan-access">
        <div>
          <strong>{{ t("detail.lanAccess") }}</strong>
          <small id="site-lan-access-hint">{{ t("detail.lanAccessHint") }}</small>
        </div>
        <Switch
          :model-value="allowLan" aria-describedby="site-lan-access-hint" :disabled="busy"
          @update:model-value="allowLan = $event"
        />
      </div>
      <label>
        {{ t("detail.headerTimeout") }}
        <input v-model.number="headerTimeoutSeconds" :disabled="busy" type="number" min="1" max="300" required />
        <small class="subtle">{{ t("detail.headerTimeoutHint") }}</small>
      </label>
      <label>
        {{ t("detail.maxConnections") }}
        <input v-model.number="maxConnections" :disabled="busy" type="number" min="1" max="1024" required />
        <small class="subtle">{{ t("detail.maxConnectionsHint") }}</small>
      </label>
      <label>
        {{ t("detail.maxConnectionsPerPeer") }}
        <input v-model.number="maxConnectionsPerPeer" :disabled="busy" type="number" min="1" max="64" required />
        <small class="subtle">{{ t("detail.maxConnectionsPerPeerHint") }}</small>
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

  <AlertDialogRoot :open="networkDialogOpen" @update:open="open => { if (!open) cancelNetworkChange() }">
    <AlertDialogPortal>
      <AlertDialogOverlay class="network-dialog-overlay" />
      <AlertDialogContent class="network-dialog">
        <AlertDialogTitle>{{ t("detail.networkConfirmTitle") }}</AlertDialogTitle>
        <AlertDialogDescription>{{ t("detail.networkConfirm") }}</AlertDialogDescription>
        <p v-if="networkError" role="alert" class="text-destructive">{{ networkError }}</p>
        <div class="network-dialog-actions">
          <Button type="button" variant="ghost" :disabled="saving" @click="cancelNetworkChange">{{ t("dialogs.cancel") }}</Button>
          <Button type="button" :disabled="saving" @click="confirmNetworkChange">
            {{ t(saving ? "detail.restarting" : "detail.networkConfirmAction") }}
          </Button>
        </div>
      </AlertDialogContent>
    </AlertDialogPortal>
  </AlertDialogRoot>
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
.lan-access { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.lan-access > div { display: grid; gap: 3px; min-width: 0; }
.lan-access strong { font-size: .89rem; font-weight: 500; }
.lan-access small { color: var(--muted-foreground); font-size: .82rem; line-height: 1.4; }
.confirmation p { margin-block: 4px 12px; }
.confirmation button + button { margin-left: 8px; }
.network-dialog-overlay { position: fixed; inset: 0; z-index: 20; background: #080e225e; backdrop-filter: blur(4px); }
.network-dialog {
  position: fixed;
  inset: 50% auto auto 50%;
  z-index: 21;
  translate: -50% -50%;
  width: min(24rem, 90vw);
  padding: 1.25rem;
  border-radius: var(--dialog-radius);
  background: var(--card);
  box-shadow: var(--floating-shadow);
}
.network-dialog h2 { font-size: 1.05rem; font-weight: 610; }
.network-dialog p { margin-top: .5rem; color: var(--muted-foreground); font-size: .87rem; }
.network-dialog-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 1.25rem; }
</style>
