<script setup lang="ts">
import { useNow } from "@vueuse/core";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import SiteFailureRow from "@/components/home/running/SiteFailureRow.vue";
import SiteRow from "@/components/sites/shared/SiteRow.vue";
import { useSitesStore } from "@/features/sites/store";

const { t } = useI18n();
const sites = useSitesStore();
/** 所有运行行共用一个时钟。 */
const now = useNow({ interval: 1000 });
/** 失败的网站单独显示重试入口，不计入正在运行的总数。 */
const failures = computed(() => sites.items.filter(site => site.live.status === "failed"));
</script>

<template>
  <SiteFailureRow v-for="site in failures" :key="site.id" :site="site" />
  <div class="section-heading">
    <h2>{{ t("home.runningSites") }} <span class="section-count">{{ sites.running.length }}</span></h2>
  </div>
  <div class="surface site-list">
    <SiteRow v-for="site in sites.running" :key="site.id" :site="site" running :now="now.getTime()" />
    <p v-if="!sites.running.length" class="py-5 text-center text-muted-foreground">
      {{ t("home.noRunning") }}
    </p>
  </div>
</template>

<style scoped>
.section-heading { min-height: 28px; margin-bottom: 8px; }
</style>
