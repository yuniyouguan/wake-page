<script setup lang="ts">
/** @file 网站的更多操作，在卡片和列表中共用。 */
import { ChartNoAxesColumn, Ellipsis, Eye, Play, Square } from "@lucide/vue";
import { DropdownMenuItem } from "reka-ui";
import { useI18n } from "vue-i18n";
import { useRouter } from "vue-router";
import AppMenu from "@/components/AppMenu.vue";
import { Button } from "@/components/ui/button";
import { type Site, siteName, useSitesStore } from "@/stores/sites";

/** 操作对应的网站。 */
defineProps<{ site: Site }>();
/** 菜单文案。 */
const { t } = useI18n();
/** 数据概览使用工作台已有的站点筛选。 */
const router = useRouter();
/** 网站的模拟运行状态。 */
const sites = useSitesStore();
</script>

<template>
  <AppMenu>
    <template #trigger>
      <Button
        variant="ghost" size="icon" :title="t('sites.more')"
        :aria-label="t('sites.more') + ' · ' + siteName(site)"
      >
        <Ellipsis />
      </Button>
    </template>
    <DropdownMenuItem @select="sites.dialog = site">
      <Eye /> {{ t("sites.preview") }}
    </DropdownMenuItem>
    <DropdownMenuItem @select="router.push({ name: 'home', query: { site: site.id } })">
      <ChartNoAxesColumn /> {{ t("sites.traffic") }}
    </DropdownMenuItem>
    <DropdownMenuItem @select="site.running = !site.running">
      <Square v-if="site.running" /><Play v-else />
      {{ t(site.running ? "sites.stop" : "sites.start") }}
    </DropdownMenuItem>
  </AppMenu>
</template>
