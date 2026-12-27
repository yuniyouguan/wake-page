<script setup lang="ts">
/** @file 展示网站快照、本机地址和两种分发入口。静态预览不操作文件或网络。 */
import { ArrowUpRight, Check, Copy, FolderOpen, Monitor, PanelsTopLeft, Wifi } from "@lucide/vue";
import QrcodeVue from "qrcode.vue";
import { SwitchRoot, SwitchThumb } from "reka-ui";
import { computed, ref, useTemplateRef, watch } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import SiteIcon from "@/features/sites/components/SiteIcon.vue";
import { useCopyAddress } from "@/features/sites/composables/useCopyAddress";
import { siteAddress, siteName } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";

/** 正在查看的网站。 */
const props = defineProps<{ site: Site }>();
/** 共享开关只提交操作，网站库统一更新记录。 */
const sites = useSitesStore();
/** 概览区文案。 */
const { t } = useI18n();
/** 复制本机地址时在原位反馈。 */
const { label, copy } = useCopyAddress();
/** 保留给文档示例的地址，不指向用户局域网内的真实设备。 */
const lanAddress = computed(() => "http://192.0.2.24:" + props.site.port);
/** 同一时间只显示一次目录或快捷方式预览。 */
const action = ref<"directory" | "shortcut">();
/** 切换共享或展开操作结果时，只滚动到足以容纳新内容的位置。 */
const qr = useTemplateRef("qr");
/** 目录与快捷方式共用同一个结果位置。 */
const result = useTemplateRef("result");
watch(() => props.site.shared, () => qr.value?.scrollIntoView({ block: "nearest" }), { flush: "post" });
watch(action, () => result.value?.scrollIntoView({ block: "nearest" }), { flush: "post" });
</script>

<template>
  <img v-if="site.preview" class="cover" :src="site.preview" :alt="siteName(site)" />
  <div v-else class="cover placeholder"><PanelsTopLeft />{{ t("detail.noPreview") }}</div>
  <p v-if="site.failedPort" role="alert" class="error">{{ t("sites.portBusy", { port: site.failedPort }) }}</p>

  <dl class="info">
    <dt>{{ t("detail.address") }}</dt>
    <dd>
      <span>{{ siteAddress(site) }}</span>
      <Button
        size="icon-sm" variant="ghost" :aria-label="t(label)" :title="t(label)"
        @click="copy(site)"
      >
        <Check v-if="label === 'sites.copied'" /><Copy v-else />
      </Button>
    </dd>
    <dt>{{ t("dialogs.folder") }}</dt>
    <dd class="path">{{ site.folder || t("detail.emptyFolder") }}</dd>
    <dt>{{ t("detail.openWith") }}</dt>
    <dd>{{ t("detail." + site.openMode) }}</dd>
  </dl>
  <p v-if="label === 'sites.copyFailed'" role="alert" class="error">{{ t(label) }}</p>

  <section class="sharing">
    <div class="share-row">
      <Wifi />
      <div>
        <h3 id="share-heading">{{ t("sites.share") }}</h3>
        <p class="subtle">{{ t("detail.lanHint") }}</p>
      </div>
      <SwitchRoot
          :model-value="site.shared" class="share-switch" aria-labelledby="share-heading"
          @update:model-value="sites.setSharing(site.id, $event)"
        >
        <SwitchThumb />
      </SwitchRoot>
    </div>
    <div v-if="site.shared" ref="qr" class="lan-preview">
      <QrcodeVue :value="lanAddress" :size="92" :margin="3" render-as="svg" />
      <div>
        <span>{{ lanAddress }}</span>
        <p class="subtle">{{ t("detail.lanDemo") }}</p>
      </div>
    </div>
  </section>

  <div class="actions">
    <Button variant="outline" size="lg" :disabled="!site.folder" @click="action = 'directory'">
      <FolderOpen data-icon="inline-start" /> {{ t("detail.directory") }}
    </Button>
    <Button variant="outline" size="lg" @click="action = 'shortcut'">
      <Monitor data-icon="inline-start" /> {{ t("detail.shortcut") }}
    </Button>
  </div>
  <div v-if="action" ref="result" :key="action" class="result" role="status">
    <template v-if="action === 'shortcut'">
      <div class="shortcut"><SiteIcon :id="site.id" /><ArrowUpRight /></div>
      <span class="truncate">{{ siteName(site) }} · {{ t("detail." + site.openMode) }}</span>
      <small class="subtle">{{ t("detail.shortcutDemo") }}</small>
    </template>
    <template v-else>
      <FolderOpen />
      <span class="path">{{ site.folder }}</span>
      <small class="subtle">{{ t("detail.folderDemo") }}</small>
    </template>
  </div>
</template>

<style scoped>
.cover {
  width: 100%;
  aspect-ratio: 2.1;
  object-fit: cover;
  object-position: top;
  border-radius: var(--panel-radius);
  background: var(--background);
  box-shadow: var(--card-shadow);
}
.placeholder { display: grid; place-content: center; justify-items: center; gap: 8px; color: var(--muted-foreground); }
.placeholder svg { width: 32px; height: 32px; }
.error { margin-top: 12px; color: var(--destructive); }
.info {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  align-items: center;
  gap: 12px 20px;
  margin-block: 16px;
}
.info dt { color: var(--muted-foreground); }
.info dd { display: flex; align-items: center; gap: 6px; }
.path, .info dd span, .lan-preview span { user-select: text; overflow-wrap: anywhere; }
.sharing { padding: 16px 0; border-block: 1px solid var(--border); }
.share-row, .lan-preview, .actions { display: flex; align-items: center; gap: 12px; }
.share-row > svg { width: 20px; height: 20px; color: var(--highlight); }
.share-switch {
  margin-left: auto;
  width: 34px;
  height: 20px;
  flex-shrink: 0;
  padding: 3px;
  border-radius: 20px;
  background: var(--offline);
  transition: background-color var(--motion-color);
}
.share-switch span {
  display: block;
  width: 14px;
  height: 14px;
  background: white;
  border-radius: 50%;
  box-shadow: 0 1px 3px #0002;
  transition: translate var(--motion-control) var(--ease-rebound), scale var(--motion-control) var(--ease-rebound);
}
.share-switch[data-state="checked"] { background: var(--primary); }
.share-switch[data-state="checked"] span { translate: 14px; }
.share-switch:active span { scale: 1.1 .94; transition-duration: var(--motion-press); }
.lan-preview, .result {
  scroll-margin: 12px;
  margin-top: 12px;
  padding: 12px;
  border-radius: var(--panel-radius);
  background: var(--background);
  animation: drawer-content var(--motion-control) var(--ease-out-soft);
}
.lan-preview svg { flex: none; border-radius: .5rem; }
.actions { margin-top: 16px; gap: 8px; flex-wrap: wrap; }
.actions button { flex: 1; }
.result { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 2px 12px; align-items: center; }
.result > :first-child { grid-row: 1 / 3; }
.shortcut { position: relative; }
.shortcut > svg { position: absolute; left: -2px; bottom: -2px; width: 12px; height: 12px; background: var(--card); }
</style>
