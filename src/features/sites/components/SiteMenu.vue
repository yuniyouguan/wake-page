<script setup lang="ts">
/** @file 网站的更多操作，在卡片和列表中共用。 */
import {
  ChartNoAxesColumn, Check, Copy, Ellipsis, Eye, PanelRight, Play, RotateCw, ScrollText, Square, Star, Wifi,
} from "@lucide/vue";
import { DropdownMenuItem, DropdownMenuSeparator } from "reka-ui";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import AppMenu from "@/components/common/AppMenu.vue";
import { Button } from "@/components/ui/button";
import { useCopyAddress } from "@/features/sites/composables/useCopyAddress";
import { siteName } from "@/features/sites/format";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";
import { useSitePanelsStore } from "@/stores/sitePanels";

/** 操作对应的网站。 */
const props = defineProps<{ site: Site }>();
/** 菜单文案。 */
const { t } = useI18n();
/** 在菜单原处说明复制结果。 */
const { label, copy } = useCopyAddress();
/** 网站的模拟运行状态。 */
const sites = useSitesStore();
/** 统一处理站点预览与详情入口。 */
const panels = useSitePanelsStore();
/** 同一网站在所有页面同步显示收藏状态。 */
const favorite = computed(() => sites.isFavorite(props.site.id));
/** 三个详情快捷入口只在目标、图标和名称上有区别。 */
const sections = [
  { target: "traffic", icon: ChartNoAxesColumn, label: "sites.traffic" },
  { target: "logs", icon: ScrollText, label: "sites.log" },
  { target: "sharing", icon: Wifi, label: "sites.share" },
] as const;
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
    <DropdownMenuItem @select="panels.details(site.id)">
      <PanelRight /> {{ t("sites.details") }}
    </DropdownMenuItem>
    <DropdownMenuItem @select="panels.preview(site.id)">
      <Eye /> {{ t("sites.preview") }}
    </DropdownMenuItem>
    <DropdownMenuItem @select="sites.toggleFavorite(site.id)">
      <Star :fill="favorite ? 'currentColor' : 'none'" /> {{ t(favorite ? "sites.unfavorite" : "sites.favorite") }}
    </DropdownMenuItem>
    <DropdownMenuSeparator />
    <DropdownMenuItem v-for="item in sections" :key="item.target" @select="panels.details(site.id, item.target)">
      <component :is="item.icon" /> {{ t(item.label) }}
    </DropdownMenuItem>
    <DropdownMenuItem v-if="site.startedAt" @select.prevent="copy(site)">
      <Check v-if="label === 'sites.copied'" /><Copy v-else /> {{ t(label) }}
    </DropdownMenuItem>
    <DropdownMenuSeparator />
    <DropdownMenuItem v-if="site.startedAt" @select="sites.restart(site.id)">
      <RotateCw /> {{ t("sites.restart") }}
    </DropdownMenuItem>
    <DropdownMenuItem @select="site.startedAt ? sites.stop(site.id) : sites.start(site.id)">
      <Square v-if="site.startedAt" /><Play v-else />
      {{ t(site.startedAt ? "sites.stop" : "sites.start") }}
    </DropdownMenuItem>
  </AppMenu>
</template>
