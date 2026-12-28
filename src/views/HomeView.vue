<script setup lang="ts">
import { Check, ChevronDown } from "@lucide/vue";
import { DropdownMenuItem } from "reka-ui";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { useRoute, useRouter } from "vue-router";
import AppMenu from "@/components/common/AppMenu.vue";
import OverviewStats from "@/components/home/overview/OverviewStats.vue";
import QuickLaunchList from "@/components/home/quick-launch/QuickLaunchList.vue";
import RunningSiteList from "@/components/home/running/RunningSiteList.vue";
import AddSiteButton from "@/components/sites/shared/AddSiteButton.vue";
import LibraryEmpty from "@/components/sites/shared/LibraryEmpty.vue";
import { useSitesStore } from "@/features/sites/store";

const { t } = useI18n();
const route = useRoute();
const router = useRouter();
const sites = useSitesStore();
/** 仅改变统计区，始终保留全部运行中项目的快捷控制。 */
const selected = computed(() => typeof route.query.site === "string" ? sites.byId.get(route.query.site) : undefined);
</script>

<template>
  <div class="page-heading">
    <div class="overview-heading">
      <h1>{{ t("home.overview") }}</h1>
      <AppMenu align="start">
        <template #trigger>
          <button class="text-action">
            <span class="truncate">{{ selected ? selected.name : t("home.all") }}</span>
            <ChevronDown />
          </button>
        </template>
        <DropdownMenuItem @select="router.replace({ name: 'home' })">
          {{ t("home.all") }} <Check v-if="!selected" class="ml-auto" />
        </DropdownMenuItem>
        <DropdownMenuItem
          v-for="site in sites.items" :key="site.id"
          @select="router.replace({ name: 'home', query: { site: site.id } })"
        >
          <span class="max-w-52 truncate">{{ site.name }}</span>
          <Check v-if="selected?.id === site.id" class="ml-auto" />
        </DropdownMenuItem>
      </AppMenu>
    </div>
    <AddSiteButton />
  </div>
  <OverviewStats :site-id="selected?.id" :total="selected ? 1 : sites.items.length"
    :running="selected ? Number(selected.live.status === 'running') : sites.running.length" />
  <LibraryEmpty v-if="!sites.items.length" />
  <QuickLaunchList v-else>
    <template #below><RunningSiteList /></template>
  </QuickLaunchList>
</template>

<style scoped>
.overview-heading { display: flex; align-items: center; gap: 12px; min-width: 0; }
.overview-heading h1 { white-space: nowrap; }
.overview-heading button { min-width: 0; max-width: 26vw; gap: .38rem; color: var(--muted-foreground); }
@media (max-width: 579px) {
  .overview-heading { flex-wrap: wrap; gap: .1rem; }
  .overview-heading button { padding: 0; max-width: 42vw; }
}
@media (max-width: 389px) {
  .overview-heading h1 { font-size: 1.3rem; }
}
</style>
