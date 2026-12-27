<script setup lang="ts">
/** @file 标题栏一键安装或更新用户级 Skill，首次使用时在原位引导，不遮挡工作台。 */
import { Check, CircleAlert, CircleArrowUp, Copy, LoaderCircle, Puzzle, X } from "@lucide/vue";
import { storeToRefs } from "pinia";
import { PopoverArrow, PopoverClose, PopoverContent, PopoverPortal, PopoverRoot, PopoverTrigger } from "reka-ui";
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { useCopyText } from "@/composables/useCopyText";
import { useSkillStore } from "@/features/skill/store";
import { desktop } from "@/lib/desktop";

/** 标题栏只保留一个入口，窄窗口通过图标区分安装、更新和已安装。 */
const actions = {
  missing: { icon: Puzzle, label: "skill.install" },
  updateAvailable: { icon: CircleArrowUp, label: "skill.update" },
  installed: { icon: Check, label: "skill.installed" },
  unreadable: { icon: CircleAlert, label: "skill.check" },
} as const;
/** 版本检测、引导和按钮交互复用同一份安装状态。 */
const skill = useSkillStore();
/** 安装进度与版本由 Store 同步，浮层只在本组件中展开。 */
const { status, busy, installed, issue } = storeToRefs(skill);
/** 首次引导、结果提示和用法复用同一浮层。 */
const open = ref(false);
/** 文案随桌面语言切换。 */
const { t } = useI18n();
/** 显示与复制共用当前语言的完整示例，保留开头的 $wakepage。 */
const sample = computed(() => t("skill.sample"));
/** 复制成功后用同一位置的对勾反馈。 */
const { label: copyLabel, copy } = useCopyText("skill.copySample");
/** 窄窗口隐藏文字后，提示和无障碍名称仍标明当前操作。 */
const label = computed(() => t(actions[status.value].label));

onMounted(async () => {
  if (await skill.check()) open.value = true;
});

/** 安装中保留按钮焦点，主动关闭引导后记住用户选择。 */
function setOpen(visible: boolean) {
  if (busy.value) return;
  open.value = visible;
  if (!visible) skill.dismissGuide();
}

/** 已打开用法时让按钮正常收起，安装完成后展示结果和重启提示。 */
async function install() {
  if (!desktop || busy.value || (installed.value && open.value && !issue.value)) return;
  await skill.install();
  open.value = true;
}
</script>

<template>
  <PopoverRoot :open="open" @update:open="setOpen">
    <PopoverTrigger as-child>
      <Button
        class="skill-install" variant="ghost" size="sm" :title="open ? undefined : label" :aria-label="label"
        :aria-disabled="busy" :aria-busy="busy" @click.capture="install"
      >
        <LoaderCircle v-if="busy" class="animate-spin" />
        <component :is="actions[status].icon" v-else />
        <span>{{ label }}</span>
      </Button>
    </PopoverTrigger>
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
  </PopoverRoot>
</template>

<style>
.skill-install {
  gap: 6px;
  color: var(--highlight);
  background: var(--nav-track);
  box-shadow: inset 0 0 0 1px var(--border);
  border-radius: 2rem;
  padding: 0 12px;
  font-size: .86rem;
}
.skill-install:hover, .skill-install[aria-expanded="true"] { background: var(--selection); }
.skill-install[aria-disabled="true"] { pointer-events: none; }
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
@media (max-width: 800px) {
  .skill-install { width: 2rem; padding: 0; }
  .skill-install span { display: none; }
}
</style>
