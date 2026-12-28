<script setup lang="ts">
import { ExternalLink, Play, Square } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import SiteMenu from "@/components/sites/shared/SiteMenu.vue";
import { useRuntimeStore } from "@/features/runtime/store";
import type { Site } from "@/features/sites/types";

const props = defineProps<{ site: Site; showStop?: boolean }>();
const { t } = useI18n();
const runtime = useRuntimeStore();
const controls = computed(() => runtime.controls(props.site));
</script>

<template>
  <div class="entry-actions">
    <slot>
      <button v-if="!controls.canCancel" class="text-action launch" :disabled="controls.busy" @click="runtime.control(site.id, 'open')">
        <ExternalLink v-if="controls.running" /><Play v-else />
        {{ t(controls.openLabel) }}
      </button>
      <button
        v-if="controls.canCancel || (showStop && controls.running)" class="text-action stop"
        @click="runtime.control(site.id, 'stop')"
      >
        <Square /> {{ t(controls.stopLabel) }}
      </button>
    </slot>
    <SiteMenu :site="site" />
  </div>
</template>

<style scoped>
.entry-actions { display: flex; align-items: center; min-width: 0; justify-content: flex-end; }
.launch svg, .stop svg { transition: scale var(--motion-control) var(--ease-rebound); }
.launch:hover svg, .stop:hover svg { scale: 1.08; }
.stop:hover { color: var(--destructive); }
.entry-actions :deep([data-slot="button"]:not([aria-pressed="true"])) { color: var(--muted-foreground); }
.entry-actions :deep([data-slot="button"] svg) { width: 1.16rem; height: 1.16rem; }
</style>
