<script setup lang="ts">
import { Star } from "@lucide/vue";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { useSitesStore } from "@/features/sites/store";
import type { Site } from "@/features/sites/types";

const props = defineProps<{ site: Site; size: "icon" | "icon-lg" }>();
const { t } = useI18n();
const sites = useSitesStore();
const favorite = computed(() => sites.isFavorite(props.site.id));
const label = computed(() => t(favorite.value ? "sites.unfavorite" : "sites.favorite"));
</script>

<template>
  <Button
    variant="ghost" :size="size" class="favorite" :aria-pressed="favorite"
    :title="label" :aria-label="label + ' · ' + site.name" @click="sites.toggleFavorite(site.id)"
  >
    <Star :fill="favorite ? 'currentColor' : 'none'" />
  </Button>
</template>

<style scoped>
.favorite[aria-pressed="true"] { color: #e7a129; }
.favorite[aria-pressed="true"] svg { animation: mark-favorite var(--motion-control) var(--ease-rebound); }
@keyframes mark-favorite { from { transform: scale(.74) rotate(-14deg); } }
</style>
