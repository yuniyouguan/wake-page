<script setup lang="ts">
import { CircleArrowUp } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { useUpdatesStore } from "@/features/updates/store";
import { useSitePanelsStore } from "@/stores/sitePanels";

const { t } = useI18n();
const panels = useSitePanelsStore();
const updates = useUpdatesStore();
const label = computed(() => t(updates.available ? "updates.available" : "updates.title"));

function open() {
  panels.showDialog("updates");
  void updates.check();
}
</script>

<template>
  <Button
    class="relative" variant="ghost" size="icon-lg" data-dialog-trigger="updates"
    :title="label" :aria-label="label" aria-haspopup="dialog" @click="open"
  >
    <CircleArrowUp />
    <span
      v-if="updates.available" aria-hidden="true"
      class="update-dot pointer-events-none absolute top-1 right-1 size-2 rounded-full bg-destructive ring-2 ring-background"
    />
  </Button>
</template>
