<script setup lang="ts">
import { Info } from "@lucide/vue";
import {
  TooltipArrow, TooltipContent, TooltipPortal, TooltipProvider, TooltipRoot, TooltipTrigger,
} from "reka-ui";
import type { Component } from "vue";
import { useI18n } from "vue-i18n";
import type { Metric } from "@/features/statistics/metrics";

defineProps<{
  stat: { id: Metric | "running" | "total"; icon: Component; value: number };
}>();
defineEmits<{ select: [] }>();
const { t } = useI18n();
</script>

<template>
  <div class="surface metric" :class="stat.id">
    <dt>
      <component :is="stat.icon" />
      {{ t("home." + stat.id) }}
      <TooltipProvider v-if="stat.id === 'visitors'" :delay-duration="240">
        <TooltipRoot>
          <TooltipTrigger as="span" tabindex="0" class="metric-help" :aria-label="t('home.visitHint')">
            <Info aria-hidden="true" />
          </TooltipTrigger>
          <TooltipPortal>
            <TooltipContent class="metric-tip" side="top" :side-offset="3" :collision-padding="8">
              {{ t("home.visitHint") }}
              <TooltipArrow :width="8" :height="4" />
            </TooltipContent>
          </TooltipPortal>
        </TooltipRoot>
      </TooltipProvider>
    </dt>
    <dd>
      <button :aria-label="t('home.' + stat.id) + ' ' + stat.value" @click="$emit('select')">
        {{ stat.value }}
      </button>
    </dd>
    <slot />
  </div>
</template>

<style scoped>
.metric {
  position: relative;
  height: 96px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  padding: 16px;
  overflow: hidden;
  transition: translate var(--motion-control) var(--ease-out-soft), box-shadow var(--motion-color);
}
.metric:has(button:hover) { translate: 0 -2px; box-shadow: var(--card-shadow), 0 6px 14px var(--hover); }
.metric:has(button:active) { translate: 0 0; transition-duration: var(--motion-press); }
.metric:has(button:focus-visible) { outline: 2px solid var(--ring); outline-offset: 2px; }
.metric button { letter-spacing: inherit; outline: none; }
.metric button::after { content: ""; position: absolute; inset: 0; }
.metric dt { display: flex; align-items: center; gap: 8px; font-size: .93rem; font-weight: 500; }
.metric:not(.visitors) dt { color: var(--muted-foreground); }
.metric dt svg { width: 1.16rem; height: 1.16rem; }
.metric-help { position: relative; z-index: 1; display: inline-flex; margin-left: -4px; cursor: help; border-radius: calc(var(--small-radius) / 2); }
.metric-help:focus-visible { outline: 1px solid currentColor; outline-offset: 2px; }
.metric dt .metric-help svg { width: 1em; height: 1em; opacity: .8; }
/* 说明浮在卡片外，箭头与缩放原点始终跟随指标名称。 */
:global(.metric-tip) {
  padding: 3px 8px;
  border-radius: var(--small-radius);
  font-size: .86rem;
  line-height: 1.2;
  background: var(--foreground);
  fill: var(--foreground);
  color: var(--background);
  box-shadow: var(--floating-shadow);
  transform-origin: var(--reka-tooltip-content-transform-origin);
  animation: tip-in var(--motion-control) var(--ease-out-soft);
}
:global(.metric-tip[data-state="closed"]) { animation: tip-out var(--motion-press) ease-in forwards; }
@keyframes tip-in { from { opacity: 0; transform: scale(.94); } }
@keyframes tip-out { to { opacity: 0; transform: scale(.97); } }
.metric dd { font-weight: 620; letter-spacing: -.035em; line-height: 1.08; font-size: 2.43rem; }
.metric.visitors {
  color: white;
  background: linear-gradient(112deg, #233fdf, #2a78ff);
}
@media (max-height: 840px), (max-width: 900px) {
  .metric { height: 88px; padding-block: 12px; }
}
@media (max-width: 900px) {
  .metric { padding-inline: 12px; }
  .metric dd { font-size: 2.08rem; }
  .metric dt { font-size: .9rem; gap: .4rem; }
}
@media (max-width: 700px) {
  .metric dt { font-size: .85rem; gap: 4px; }
}
@media (max-width: 389px) {
  .metric { padding: .8rem .6rem; }
  .metric dt { font-size: .85rem; line-height: 1.25; }
  .metric dd { font-size: 2.1rem; }
}
</style>
