<script setup lang="ts">
/** 在列表中共享父级时钟。运行行显示时长，网站库行显示最近使用时间。 */
import { Clock3 } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import SiteActions from "@/components/sites/shared/SiteActions.vue";
import SiteIdentity from "@/components/sites/shared/SiteIdentity.vue";
import SiteStatus from "@/components/sites/shared/SiteStatus.vue";
import { siteAddress, siteTypeLabels } from "@/features/sites/format";
import type { Site } from "@/features/sites/types";
import "@/components/sites/shared/site-layout.css";

const props = defineProps<{ site: Site; now: number; running?: boolean }>();
const { t, locale } = useI18n();
/** 时长不受时区和跨天影响。 */
const duration = computed(() => {
  const { live } = props.site;
  if (live.status !== "running") return "";
  const elapsed = Math.max(0, Math.floor((props.now - live.startedAt) / 1000));
  return [Math.floor(elapsed / 3600), Math.floor(elapsed / 60) % 60, elapsed % 60]
    .map(part => String(part).padStart(2, "0")).join(":");
});
/** 按分钟、小时或天显示最近使用时间，悬停可查看具体时间。 */
const lastUsed = computed(() => {
  if (!props.site.lastUsed) return t("sites.never");
  const minutes = Math.floor((props.now - props.site.lastUsed) / 60000);
  if (minutes < 1) return t("sites.justNow");
  const format = new Intl.RelativeTimeFormat(locale.value, { numeric: "auto", style: "short" });
  if (minutes < 60) return format.format(-minutes, "minute");
  if (minutes < 1440) return format.format(-Math.floor(minutes / 60), "hour");
  return format.format(-Math.floor(minutes / 1440), "day");
});
</script>

<template>
  <article class="site-entry" data-site-entry="row">
    <div class="entry-info" :class="running ? 'running-row' : 'library-row'">
      <SiteIdentity :site="site" />
      <span v-if="!running" class="entry-type">{{ siteTypeLabels[site.service.driver] }}</span>
      <SiteStatus :status="site.live.status" />
      <span class="entry-address" :title="siteAddress(site)">
        <span v-if="running">localhost:</span>{{ site.service.port }}
      </span>
      <span v-if="running" class="duration" :title="t('home.uptime')"><Clock3 /> {{ duration }}</span>
      <span v-else class="last-used truncate" :title="site.lastUsed ? new Date(site.lastUsed).toLocaleString(locale) : undefined">
        {{ lastUsed }}
      </span>
      <SiteActions :site="site" show-stop />
    </div>
  </article>
</template>

<style scoped>
.duration { display: flex; align-items: center; min-width: 0; gap: 6px; user-select: text; font-variant-numeric: tabular-nums; }
.duration, .last-used, .entry-type { color: var(--muted-foreground); white-space: nowrap; }
.duration svg { width: .97rem; height: .97rem; }
.running-row { display: grid; align-items: center; column-gap: 8px; grid-template-columns: 1.3fr .65fr 1.2fr 1fr auto; }
.site-entry .entry-info {
  padding-inline: 0;
  min-height: 48px;
  font-size: .92rem;
}
.site-entry .entry-actions { gap: 12px; }
.site-entry + .site-entry { box-shadow: inset 0 1px var(--border); }
.site-entry :deep(.entry-name) { font-size: .97rem; }
.site-entry :deep(.text-action) { font-size: .9rem; min-width: 4.8rem; }
/* 矮窗口下适当收紧列表行距。 */
@media (max-height: 840px) {
  .site-entry .library-row { min-height: 44px; }
}
@media (max-width: 900px) {
  .running-row { grid-template-columns: minmax(0, 1fr) 5.2rem 7.4rem 6.2rem auto; }
  .site-entry .entry-actions { gap: 4px; }
  .site-entry :deep(.text-action) { min-width: 4rem; padding-inline: 4px; }
  .site-entry .entry-status { gap: 4px; }
}
@media (max-width: 700px) {
  .running-row { grid-template-columns: minmax(0, 1fr) 5rem 7rem 5.5rem auto; }
  .site-entry :deep(.entry-name) { font-size: .94rem; }
  .duration { gap: 3px; }
}
@media (max-width: 579px) {
  .running-row { grid-template-columns: minmax(0, 1fr) 6rem auto; }
  .running-row .entry-status, .running-row .entry-address, .site-entry :deep(.stop) { display: none; }
}
</style>
