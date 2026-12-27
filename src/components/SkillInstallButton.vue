<script setup lang="ts">
/** @file 标题栏一键安装或更新用户级 Skill，首次使用时在原位引导，不遮挡工作台。 */
import { Check, CircleAlert, CircleArrowUp, Copy, LoaderCircle, Puzzle, X } from "@lucide/vue";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { PopoverArrow, PopoverClose, PopoverContent, PopoverPortal, PopoverRoot, PopoverTrigger } from "reka-ui";
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { Button } from "@/components/ui/button";
import { useCopyText } from "@/composables/useCopyText";

/** 标题栏只保留一个入口，窄窗口通过图标区分安装、更新和已安装。 */
const actions = {
  missing: { icon: Puzzle, label: "skill.install" },
  updateAvailable: { icon: CircleArrowUp, label: "skill.update" },
  installed: { icon: Check, label: "skill.installed" },
  unreadable: { icon: CircleAlert, label: "skill.check" },
} as const;
/** 启动检查与写入结果使用相同的版本状态。 */
type SkillStatus = keyof typeof actions;

/** 用户已看过引导。安装状态始终以实际文件为准。 */
const guideKey = "wakepage.skillGuideSeen";
/** 当前语言下的按钮、指引与错误提示。 */
const { t, te } = useI18n();
/** 显示与复制共用当前语言的完整示例，保留开头的 $wakepage。 */
const sample = computed(() => t("skill.sample"));
/** 复制成功后用同一位置的对勾反馈。 */
const { label: copyLabel, copy } = useCopyText("skill.copySample");
/** 浏览器预览只能说明桌面端的操作方式。 */
const desktop = isTauri();
/** 写入期间保留按钮焦点，阻止重复提交。 */
const busy = ref(false);
/** 是否显示指向安装按钮的轻量提示。 */
const open = ref(false);
/** 版本以本机文件为准，不将上次检测结果写入偏好设置。 */
const status = ref<SkillStatus>("missing");
/** 同版和更高版本都能直接查看用法。 */
const installed = computed(() => status.value === "installed");
/** 读写失败或服务不可用时，在原位置说明如何重试。 */
const issue = ref("");
/** 窄窗口隐藏文字后，提示和无障碍名称仍标明当前操作。 */
const label = computed(() => t(actions[status.value].label));

onMounted(async () => {
  if (!desktop) return;
  const current = await invoke<SkillStatus>("skill_status").catch(() => "unreadable" as const);
  if (busy.value || open.value) return;
  status.value = current;
  if (current === "missing" && !localStorage.getItem(guideKey)) open.value = true;
});

/** 点击关闭、按 Esc 或离开引导后，下次启动不再自动弹出。 */
function setOpen(visible: boolean) {
  if (busy.value) return;
  open.value = visible;
  if (!visible && desktop) localStorage.setItem(guideKey, "true");
}

/** 在 Reka 切换弹层前处理安装和更新，写入成功后直接显示重启提示。 */
async function install() {
  if (!desktop || busy.value || (installed.value && open.value && !issue.value)) return;
  busy.value = true;
  issue.value = "";
  localStorage.setItem(guideKey, "true");
  try {
    status.value = await invoke<SkillStatus>("install_skill");
    if (status.value === "unreadable") issue.value = status.value;
  } catch (cause) {
    const code = String(cause);
    // 服务异常发生在落盘之后，已安装的 Skill 不需要撤销。
    if (code === "PORT_IN_USE" || code === "LISTEN_FAILED") status.value = "installed";
    issue.value = te("skill.errors." + code) ? code : "SKILL_WRITE_FAILED";
  } finally {
    busy.value = false;
    open.value = true;
  }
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
@keyframes skill-hint-out { to { opacity: 0; transform: scale(.97); } }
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
