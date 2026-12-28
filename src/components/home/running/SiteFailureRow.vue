<script setup lang="ts">
import { CircleAlert } from "@lucide/vue";
import { useI18n } from "vue-i18n";
import { useRuntimeStore } from "@/features/runtime/store";
import type { Site } from "@/features/sites/types";
import { explain } from "@/lib/issues";
import { useSitePanelsStore } from "@/stores/sitePanels";

defineProps<{ site: Site }>();
const { t } = useI18n();
const runtime = useRuntimeStore();
const panels = useSitePanelsStore();
</script>

<template>
  <div class="failure surface" role="alert">
    <CircleAlert />
    <button class="truncate" @click="panels.details(site.id, 'settings')">{{ site.name }}</button>
    <span>{{ explain(site.live.error) }}</span>
    <button class="text-action" @click="runtime.control(site.id, 'start')">{{ t("sites.retry") }}</button>
  </div>
</template>

<style scoped>
.failure { display: flex; align-items: center; gap: 12px; padding: 10px 16px; margin-bottom: 12px; font-size: .9rem; }
.failure svg { color: var(--destructive); }
.failure span { flex: 1; color: var(--muted-foreground); }
.failure button:first-of-type { max-width: 24%; font-weight: 600; }
.failure button:last-of-type { margin-left: auto; color: var(--highlight); }
</style>
