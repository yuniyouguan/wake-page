<script setup lang="ts">
/** @file 网站当前状态、封面、本机访问及来源。 */
import { invoke } from "@tauri-apps/api/core";
import { Camera, Check, Copy, ExternalLink, FolderOpen, PanelsTopLeft } from "@lucide/vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { useRuntimeStore } from "@/features/runtime/store";
import SiteCover from "@/features/sites/components/SiteCover.vue";
import { useCopyText } from "@/composables/useCopyText";
import { sitePath } from "@/features/sites/format";
import type { Site } from "@/features/sites/types";
import { explain } from "@/lib/issues";
import { useNoticeStore } from "@/stores/notice";

/** 当前抽屉选择的网站。 */
const props = defineProps<{ site: Site }>();
/** 当前语言和日期格式。 */
const { t, locale } = useI18n();
/** 操作由原生端按站点 ID 定位实际数据。 */
const runtime = useRuntimeStore();
/** 复制真实链接，含嵌套入口。 */
const { label, copy } = useCopyText("sites.copy");
/** 目录打开失败时给出提示。 */
const notice = useNoticeStore();

/** 两个动作都由后端按网站 ID 定位，成功时无需本地改写网站状态。 */
function request(command: "refresh_cover" | "open_site_folder") {
  return invoke(command, { id: props.site.id }).catch(notice.report);
}
</script>

<template>
  <div class="cover-box">
    <SiteCover :site="site">
      <div><PanelsTopLeft />{{ t("dialogs.noPreview") }}</div>
    </SiteCover>
  </div>
  <div class="flex items-center justify-between gap-2 mt-2">
    <small class="subtle" role="status">
      <template v-if="site.capturing">{{ t("detail.queued") }}</template>
      <template v-else-if="site.coverFailed">{{ t("errors.COVER_FAILED") }}</template>
      <template v-else-if="site.cover">{{ t("detail.captured", { time: new Date(site.cover).toLocaleString(locale) }) }}</template>
      <template v-else>{{ t("detail.noPreview") }}</template>
    </small>
    <button v-if="site.url" class="text-action shrink-0" :disabled="site.capturing" @click="request('refresh_cover')">
      <Camera />{{ t("detail.refresh") }}
    </button>
  </div>
  <p v-if="site.error" role="alert" class="mt-3 text-destructive">{{ explain(site.error) }}</p>
  <dl>
    <dt>{{ t("inspection.path") }}</dt>
    <dd>
      <span>{{ sitePath(site) }}</span>
      <Button variant="ghost" size="icon" :aria-label="t('detail.directory')" :title="t('detail.directory')" @click="request('open_site_folder')">
        <FolderOpen />
      </Button>
    </dd>
    <dt>{{ t("detail.entry") }}</dt><dd>{{ site.entry }}</dd>
    <dt>{{ t("detail.scope") }}</dt><dd>{{ t("inspection." + site.scope) }}</dd>
    <dt>{{ t("detail.address") }}</dt>
    <dd v-if="site.url">
      <button class="site-link" :disabled="runtime.busy(site)" @click="runtime.control(site.id, 'open')">
        {{ site.url }} <ExternalLink />
      </button>
      <Button variant="ghost" size="icon" :aria-label="t(label)" :title="t(label)" @click="copy(site.url)">
        <Check v-if="label === 'sites.copied'" /><Copy v-else />
      </Button>
    </dd>
    <dd v-else>localhost:{{ site.port }}</dd>
    <dt>{{ t("sites.lastUsed") }}</dt>
    <dd>{{ site.lastUsed ? new Date(site.lastUsed).toLocaleString(locale) : t("sites.never") }}</dd>
  </dl>
</template>

<style scoped>
.cover-box {
  display: grid;
  aspect-ratio: 8 / 5;
  overflow: hidden;
  border-radius: .8rem;
  background: var(--muted);
  border: 1px solid var(--border);
}
.cover-box > div { align-self: center; justify-items: center; color: var(--muted-foreground); font-size: .88rem; }
.cover-box > div svg { width: 2.2rem; height: 2.2rem; margin: 0 auto 8px; }
.cover-box :deep(img) { width: 100%; height: 100%; object-fit: cover; }
dl { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 14px 16px; align-items: center; margin-top: 20px; }
dt { color: var(--muted-foreground); }
dd { display: flex; align-items: center; justify-content: space-between; gap: 8px; overflow-wrap: anywhere; user-select: text; }
.site-link { text-align: left; color: var(--highlight); }
.site-link svg { display: inline; width: 1em; height: 1em; }
</style>
