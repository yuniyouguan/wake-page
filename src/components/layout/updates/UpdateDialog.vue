<script setup lang="ts">
import { Check, Download, LoaderCircle, RefreshCw } from "@lucide/vue";
import { storeToRefs } from "pinia";
import { DialogClose, DialogDescription, DialogTitle } from "reka-ui";
import { computed, defineAsyncComponent } from "vue";
import { useI18n } from "vue-i18n";
import { version } from "../../../../package.json";
import { Button } from "@/components/ui/button";
import { useUpdatesStore } from "@/features/updates/store";

const ReleaseNotes = defineAsyncComponent(() => import("@/components/layout/updates/ReleaseNotes.vue"));
const { t } = useI18n();
const updates = useUpdatesStore();
const { available, checking, progress, error } = storeToRefs(updates);
const download = computed(() => progress.value?.phase === "downloading" ? progress.value : undefined);
const percent = computed(() => {
  const item = download.value;
  return item?.total ? Math.floor(item.downloaded / item.total * 100) : undefined;
});
</script>

<template>
  <div class="update-heading">
    <img src="/wakepage.svg" alt="" />
    <div>
      <DialogTitle v-if="available">{{ t("updates.available") }} <span>v{{ available.version }}</span></DialogTitle>
      <DialogTitle v-else>{{ t("updates.title") }}</DialogTitle>
      <DialogDescription v-if="available" :class="{ 'sr-only': !available.notes }">{{ t("updates.notes") }}</DialogDescription>
      <DialogDescription v-else>WakePage v{{ version }}</DialogDescription>
    </div>
  </div>

  <ReleaseNotes v-if="available?.notes" :notes="available.notes" />

  <div class="update-status" role="status">
    <span v-if="!updates.supported">{{ t("settings.windowsOnly") }}</span>
    <template v-else-if="(checking && !available) || progress">
      <LoaderCircle class="size-4 animate-spin text-primary" />
      {{ t("updates." + (progress?.phase ?? "checking")) }}
      <span v-if="percent !== undefined" class="ml-auto tabular-nums">{{ percent }}%</span>
    </template>
    <span v-else-if="error" role="alert" class="text-destructive">{{ t("updates.errors." + error) }}</span>
    <template v-else-if="!available">
      <Check class="size-4 text-primary" />{{ t("updates.current") }}
    </template>
  </div>
  <progress v-if="download" :value="percent" max="100" :aria-label="t('updates.downloading')" />

  <div class="mt-5 flex flex-wrap justify-end gap-2">
    <DialogClose as-child>
      <Button variant="ghost">{{ t(available && !progress ? "updates.later" : "app.close") }}</Button>
    </DialogClose>
    <template v-if="updates.supported && !progress">
      <Button v-if="updates.canInstall" :disabled="checking" @click="updates.install">
        <LoaderCircle v-if="checking" class="animate-spin" />
        <Download v-else />{{ t("updates.install") }}
      </Button>
      <Button v-else-if="!checking" @click="updates.check">
        <RefreshCw />{{ t("updates.check") }}
      </Button>
    </template>
  </div>
</template>

<style scoped>
.update-heading { display: flex; align-items: center; gap: 12px; }
.update-heading img { width: 44px; }
.update-heading p { margin-top: 4px; }
.update-heading span { color: var(--highlight); font-variant-numeric: tabular-nums; }
.update-status:not(:empty) { margin-top: 16px; display: flex; align-items: center; gap: 8px; font-size: .9rem; }
progress { display: block; width: 100%; height: 6px; margin-top: 8px; overflow: hidden; border-radius: var(--pill-radius); accent-color: var(--primary); }
</style>
