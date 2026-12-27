<script setup lang="ts">
/** @file 卡片、预览和概览共用本地封面。换图成功前保留旧图。 */
import { invoke } from "@tauri-apps/api/core";
import { PanelsTopLeft } from "@lucide/vue";
import { useAsyncState, useObjectUrl } from "@vueuse/core";
import { watch } from "vue";
import type { Site } from "@/features/sites/types";

/** 只接收网站 ID 与版本，前端无需磁盘路径访问能力。 */
const props = defineProps<{ site: Pick<Site, "id" | "cover" | "name"> }>();
/** 图片只按站点与版本变化加载。刷新原图时保留上个版本，过期请求由 VueUse 丢弃。 */
const { state: image, executeImmediate: load } = useAsyncState(async () => {
  if (!props.site.cover) return;
  const bytes = await invoke<ArrayBuffer>("read_cover", { id: props.site.id });
  return new Blob([bytes], { type: "image/webp" });
}, undefined, { resetOnExecute: false });
/** 换图或卸载时自动释放旧对象地址。 */
const url = useObjectUrl(image);

watch([() => props.site.id, () => props.site.cover], ([id], [previous]) => {
  if (previous !== id) image.value = undefined;
  void load();
});
</script>

<template>
  <img v-if="url" :src="url" :alt="site.name" draggable="false" @error="image = undefined" />
  <slot v-else><PanelsTopLeft class="no-snapshot" aria-hidden="true" /></slot>
</template>
