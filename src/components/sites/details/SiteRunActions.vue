<script setup lang="ts">
import { ExternalLink, Play, RotateCw, Square } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { useRuntimeStore } from "@/features/runtime/store";
import type { Site } from "@/features/sites/types";

const props = defineProps<{ site: Site }>();
const { t } = useI18n();
const runtime = useRuntimeStore();
const controls = computed(() => runtime.controls(props.site));
</script>

<template>
  <template v-if="controls.running">
    <Button variant="outline" :disabled="controls.busy" @click="runtime.control(site.id, 'restart')">
      <RotateCw />{{ t("sites.restart") }}
    </Button>
    <Button variant="destructive" @click="runtime.control(site.id, 'stop')">
      <Square />{{ t(controls.stopLabel) }}
    </Button>
    <Button :disabled="controls.busy" @click="runtime.control(site.id, 'open')">
      <ExternalLink />{{ t(controls.openLabel) }}
    </Button>
  </template>
  <Button v-else-if="controls.canCancel" variant="outline" @click="runtime.control(site.id, 'stop')">
    {{ t(controls.stopLabel) }}
  </Button>
  <template v-else>
    <Button variant="outline" :disabled="controls.busy" @click="runtime.control(site.id, 'start')">
      <Play />{{ t("sites.startOnly") }}
    </Button>
    <Button :disabled="controls.busy" @click="runtime.control(site.id, 'open')">
      <ExternalLink />{{ t(site.live.status === "failed" ? "sites.retry" : controls.openLabel) }}
    </Button>
  </template>
</template>
