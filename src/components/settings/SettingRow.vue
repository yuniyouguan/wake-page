<script setup lang="ts">
import type { Component } from "vue";

defineProps<{
  icon: Component;
  title: string;
  control?: string;
  labelId?: string;
  hint?: string;
  error?: string;
}>();
</script>

<template>
  <div class="setting-row">
    <component :is="icon" />
    <div>
      <label v-if="control" :for="control">{{ title }}</label>
      <span v-else :id="labelId">{{ title }}</span>
      <p v-if="hint" :id="control + '-hint'">{{ hint }}</p>
      <p v-if="error" role="alert">{{ error }}</p>
    </div>
    <slot />
  </div>
</template>

<style scoped>
.setting-row {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: center;
  gap: 12px;
  padding: 16px 0;
  font-weight: 530;
}
.setting-row + .setting-row { border-top: 1px solid var(--border); }
.setting-row > svg { width: 1.3rem; height: 1.3rem; color: var(--highlight); }
.setting-row p { font-size: .88rem; font-weight: 400; color: var(--muted-foreground); margin-top: 4px; }
.setting-row p[role="alert"] { color: var(--destructive); }
.setting-row:has([role="switch"]:enabled) label { cursor: pointer; }
@media (max-width: 700px), (max-height: 580px) {
  .setting-row { padding-block: 12px; }
}
@media (max-height: 500px) {
  .setting-row { padding-block: 8px; }
}
</style>
