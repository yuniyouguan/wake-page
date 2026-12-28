<script setup lang="ts">
import { Check, Copy, X } from "@lucide/vue";
import { storeToRefs } from "pinia";
import { PopoverArrow, PopoverClose, PopoverContent, PopoverPortal } from "reka-ui";
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { useCopyText } from "@/composables/useCopyText";
import { useSkillStore } from "@/features/skill/store";
import { desktop } from "@/lib/desktop";

defineProps<{ label: string }>();
const { t } = useI18n();
const { installed, issue } = storeToRefs(useSkillStore());
/** 显示与复制共用当前语言的完整示例，保留开头的 $wakepage。 */
const sample = computed(() => t("skill.sample"));
/** 复制成功后用同一位置的对勾反馈。 */
const { label: copyLabel, copy } = useCopyText("skill.copySample");
</script>

<template>
  <PopoverPortal>
    <PopoverContent
      class="skill-guide" side="bottom" :side-offset="7" :collision-padding="12"
      @open-auto-focus.prevent
    >
      <PopoverArrow :width="14" :height="7" class="fill-popover" />
      <PopoverClose as-child>
        <Button variant="ghost" size="icon-xs" class="absolute top-2 right-2" :aria-label="t('app.close')"><X /></Button>
      </PopoverClose>
      <div aria-live="polite">
        <template v-if="issue">
          <strong>{{ installed ? label : t("skill.failed") }}</strong>
          <p role="alert">{{ t("skill.errors." + issue) }}</p>
          <p v-if="installed">{{ t("skill.restart") }}</p>
        </template>
        <template v-else-if="!desktop">
          <strong>{{ t("skill.install") }}</strong>
          <p>{{ t("skill.browser") }}</p>
        </template>
        <template v-else>
          <div class="guide-heading">
            <span>{{ installed ? 2 : 1 }} / 2</span>
            <strong>{{ t(installed ? "skill.restart" : "skill.welcome") }}</strong>
          </div>
          <p>{{ t(installed ? "skill.usage" : "skill.hint") }}</p>
          <div v-if="installed" class="skill-sample">
            <code>{{ sample }}</code>
            <Button
              variant="ghost" size="icon-sm" :title="t(copyLabel)" :aria-label="t(copyLabel)"
              @click="copy(sample)"
            >
              <Check v-if="copyLabel === 'sites.copied'" class="text-green-500" />
              <Copy v-else />
            </Button>
          </div>
          <p v-if="copyLabel === 'sites.copyFailed'" role="alert">{{ t(copyLabel) }}</p>
        </template>
      </div>
    </PopoverContent>
  </PopoverPortal>
</template>

<style>
/* 弹层由 Reka 挂到 body，与公用菜单一样用独立类名限定样式。 */
.skill-guide {
  width: min(21rem, calc(100vw - 24px));
  padding: 14px 16px;
  color: var(--popover-foreground);
  background: var(--popover);
  border-radius: var(--panel-radius);
  box-shadow: var(--floating-shadow), 0 0 0 1px var(--border);
  transform-origin: var(--reka-popover-content-transform-origin);
}
.skill-guide[data-state="open"] { animation: skill-hint var(--motion-control) var(--ease-out-soft); }
.skill-guide[data-state="closed"] { animation: skill-out 120ms ease-in forwards; pointer-events: none; }
@keyframes skill-hint { from { opacity: 0; transform: scale(.96); } }
@keyframes skill-out { to { opacity: 0; transform: scale(.97); } }
.skill-guide .guide-heading { display: flex; align-items: center; gap: 8px; }
.skill-guide .guide-heading span { color: var(--highlight); font-size: .77rem; font-weight: 600; }
.skill-guide strong { font-size: .96rem; padding-right: 20px; }
.skill-guide p { overflow-wrap: anywhere; color: var(--muted-foreground); margin-top: 6px; font-size: .88rem; line-height: 1.6; }
.skill-sample {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 4px;
  margin-top: 10px;
  padding: 4px 4px 4px 8px;
  background: var(--hover);
  border-radius: var(--radius);
}
.skill-sample code { font-size: .82rem; overflow-wrap: anywhere; user-select: all; }
.skill-sample button { border-radius: calc(var(--radius) - 4px); }
</style>
