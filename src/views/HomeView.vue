<script setup lang="ts">
/** @file 工作台。快速切换网站统计、打开最近使用的网页或管理运行中的项目。 */
import { Check, ChevronDown, ChevronRight } from "@lucide/vue";
import { DropdownMenuItem } from "reka-ui";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { RouterLink, useRoute, useRouter } from "vue-router";
import AddSiteButton from "@/components/AddSiteButton.vue";
import AppMenu from "@/components/AppMenu.vue";
import OverviewStats from "@/components/OverviewStats.vue";
import SiteEntry from "@/components/SiteEntry.vue";
import { useSiteCapacity } from "@/composables/useSiteCapacity";
import { siteName, useSitesStore } from "@/stores/sites";

/** 工作台翻译。 */
const { t } = useI18n();
/** 当前路由携带从网站菜单跳转过来的统计范围。 */
const route = useRoute();
/** 切换统计范围时保留当前页面。 */
const router = useRouter();
/** 最近记录和运行列表共用网站库数据。 */
const sites = useSitesStore();
/** 先给运行列表留出位置，再用剩余空间展示最近使用的网站。 */
const capacity = useSiteCapacity();
/** 仅改变统计区，始终保留全部运行中项目的快捷控制。 */
const selected = computed(() => sites.sites.find(site => site.id === route.query.site));
</script>

<template>
  <div class="page-heading">
    <div class="overview-heading">
      <h1>{{ t("home.overview") }}</h1>
      <AppMenu align="start">
        <template #trigger>
          <button class="text-action">
            <span class="truncate">{{ selected ? siteName(selected) : t("home.all") }}</span>
            <ChevronDown />
          </button>
        </template>
        <DropdownMenuItem @select="router.replace({ name: 'home' })">
          {{ t("home.all") }} <Check v-if="!selected" class="ml-auto" />
        </DropdownMenuItem>
        <DropdownMenuItem
          v-for="site in sites.sites" :key="site.id"
          @select="router.replace({ name: 'home', query: { site: site.id } })"
        >
          <span class="max-w-52 truncate">{{ siteName(site) }}</span>
          <Check v-if="selected?.id === site.id" class="ml-auto" />
        </DropdownMenuItem>
      </AppMenu>
    </div>
    <AddSiteButton />
  </div>
  <OverviewStats :sites="selected ? [selected] : sites.sites" />

  <div class="section-heading">
    <h2>{{ t("home.recent") }}</h2>
    <RouterLink to="/sites" class="text-action">{{ t("home.seeAll") }} <ChevronRight /></RouterLink>
  </div>
  <div ref="area" class="site-area">
    <div ref="entries" class="site-grid recent">
      <SiteEntry v-for="site in sites.sites.slice(0, capacity)" :key="site.id" :site="site" view="recent" />
    </div>

    <section ref="tail">
      <div class="section-heading">
        <h2>{{ t("home.runningSites") }}</h2>
      </div>
      <div class="surface site-list">
        <SiteEntry v-for="site in sites.running" :key="site.id" :site="site" view="list" />
        <p v-if="!sites.running.length" class="py-5 text-center text-muted-foreground">
          {{ t("home.noRunning") }}
        </p>
      </div>
    </section>
  </div>
</template>

<style scoped>
.overview-heading { display: flex; align-items: center; gap: 12px; min-width: 0; }
.overview-heading h1 { white-space: nowrap; }
.overview-heading button { min-width: 0; max-width: 26vw; gap: .38rem; color: var(--muted-foreground); }
.section-heading { min-height: 28px; margin-bottom: 8px; }
.page > .section-heading { margin-top: var(--section-gap); }
section { padding-block: var(--section-gap) 16px; }
.section-heading a { gap: 4px; padding: 4px 0 4px 8px; font-size: .87rem; color: var(--muted-foreground); }
.section-heading a:hover { color: var(--highlight); }
/* 最近使用只展示名称，小窗口也能容纳三列。 */
@container (576px <= width < 736px) {
  .recent { --site-columns: 3; }
}
@media (max-width: 579px) {
  .overview-heading { flex-wrap: wrap; gap: .1rem; }
  .overview-heading button { padding: 0; max-width: 42vw; }
}
@media (max-width: 389px) {
  .overview-heading h1 { font-size: 1.3rem; }
}
</style>
