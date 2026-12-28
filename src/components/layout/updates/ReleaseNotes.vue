<script setup lang="ts">
import { computed } from "vue";
import { renderNotes } from "@/features/updates/notes";

const props = defineProps<{ notes: string }>();
const html = computed(() => renderNotes(props.notes));
</script>

<template>
  <div class="release-notes" v-html="html" />
</template>

<style scoped>
.release-notes {
  margin-top: 12px;
  font-size: .9rem;
  line-height: 1.65;
  overflow-wrap: anywhere;
  user-select: text;
}
.release-notes :deep(:is(h1, h2, h3, h4, h5, h6)) { padding: 0; font-size: .97rem; font-weight: 600; }
.release-notes :deep(p) { margin: 0; color: inherit; font-size: inherit; }
.release-notes :deep(ul) { list-style: disc; }
.release-notes :deep(ol) { list-style: decimal; }
.release-notes :deep(:is(ul, ol)) { padding-left: 1.35em; }
.release-notes :deep(li::marker) { color: var(--highlight); }
.release-notes :deep(li + li) { margin-top: 4px; }
.release-notes :deep(blockquote) { padding-left: 12px; border-left: 3px solid var(--border); color: var(--muted-foreground); }
.release-notes :deep(pre) { white-space: pre-wrap; }
.release-notes :deep(code) { background: var(--muted); padding: 1px 4px; border-radius: var(--small-radius); font-size: .9em; }
.release-notes :deep(> * + *) { margin-top: 12px; }
</style>
