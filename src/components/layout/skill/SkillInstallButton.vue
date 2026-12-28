<script setup lang="ts">
/** @file 标题栏一键安装或更新用户级 Skill，首次使用时在原位引导，不遮挡工作台。 */
import { Check, CircleAlert, CircleArrowUp, LoaderCircle, Puzzle } from "@lucide/vue";
import { storeToRefs } from "pinia";
import { PopoverRoot, PopoverTrigger } from "reka-ui";
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import SkillGuide from "@/components/layout/skill/SkillGuide.vue";
import { Button } from "@/components/ui/button";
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
    <SkillGuide :label="label" />
  </PopoverRoot>
</template>

<style>
.skill-install {
  gap: 6px;
  color: var(--highlight);
  background: var(--nav-track);
  box-shadow: inset 0 0 0 1px var(--border);
  border-radius: var(--pill-radius);
  corner-shape: round;
  padding: 0 12px;
  font-size: .86rem;
}
.skill-install:hover, .skill-install[aria-expanded="true"] { background: var(--selection); }
.skill-install[aria-disabled="true"] { pointer-events: none; }
@media (max-width: 800px) {
  .skill-install { width: 2rem; padding: 0; }
  .skill-install span { display: none; }
}
</style>
