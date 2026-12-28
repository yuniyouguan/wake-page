<script setup lang="ts">
/** @file 网站事件和应用日志共用查看器。只导出当前筛选结果，清理前说明实际范围。 */
import { Check, ChevronDown, Download, Pause, Play, Search, Trash2 } from "@lucide/vue";
import { DropdownMenuItem } from "reka-ui";
import { computed, ref, useTemplateRef, watchPostEffect } from "vue";
import { useI18n } from "vue-i18n";
import AppMenu from "@/components/common/AppMenu.vue";
import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import { useLogsStore } from "@/features/logs/store";
import { useNoticeStore } from "@/stores/notice";

/** 行内容由各模块提供，这里不访问数据库或文件目录。 */
const props = defineProps<{
  /** 按时间正序的可导出文本。 */
  lines: { text: string; level: string }[];
  /** 清理的影响范围。 */
  warning: string;
  /** 当前读取失败的说明。 */
  error: string;
  /** 清理已结束的历史或应用日志。 */
  clear: () => Promise<void>;
}>();
/** 允许用户重新读取当前记录。 */
defineEmits<{ retry: [] }>();
/** 当前语言。 */
const { t } = useI18n();
/** 两类记录共用导出流程，清理由当前查询决定范围。 */
const logs = useLogsStore();
/** 导出完成后给出反馈。 */
const notice = useNoticeStore();
/** 仅过滤可见文本。 */
const query = ref("");
/** 按日志严重性筛选。 */
const level = ref("all");
/** 用户可暂停自动定位到最新一条。 */
const follow = ref(true);
/** 确认清理时不触发导出。 */
const confirm = ref(false);
/** 系统对话框和日志操作期间锁定按钮。 */
const waiting = ref(false);
/** 滚动视口内的最后一条作为跟随目标。 */
const list = useTemplateRef("list");
/** 搜索、级别与外部的运行批次筛选可以组合。 */
const matches = computed(() => {
  const search = query.value.trim().toLowerCase();
  return props.lines.filter(line =>
    (level.value === "all" || line.level === level.value) && line.text.toLowerCase().includes(search),
  );
});

watchPostEffect(() => {
  if (!follow.value || !matches.value.length) return;
  const area = list.value?.closest('[data-slot="scroll-area-viewport"]');
  if (area) area.scrollTop = area.scrollHeight;
});

/** 文件选择取消时保留查询与选择，清理失败时保留已有内容。 */
async function run(action: "export" | "clear") {
  waiting.value = true;
  try {
    if (action === "export") {
      const lines = matches.value.map(line => line.text);
      if (await logs.exportLog(lines)) notice.show(t("logs.exported"));
    } else {
      await props.clear();
      confirm.value = false;
    }
  } catch (cause) {
    notice.report(cause);
  } finally {
    waiting.value = false;
  }
}
</script>

<template>
  <div class="log-viewer">
    <div class="log-tools">
      <label class="log-filter">
        <Search aria-hidden="true" />
        <input v-model="query" :aria-label="t('logs.search')" :placeholder="t('logs.search')" spellcheck="false" />
      </label>
      <AppMenu>
        <template #trigger>
          <button class="text-action">{{ t("logs." + level) }} <ChevronDown /></button>
        </template>
        <DropdownMenuItem v-for="value in ['all', 'info', 'warn', 'error']" :key="value" @select="level = value">
          {{ t("logs." + value) }}<Check v-if="value === level" class="ml-auto" />
        </DropdownMenuItem>
      </AppMenu>
    </div>
    <p v-if="error" class="text-destructive" role="alert">
      {{ error }} <button class="text-action" @click="$emit('retry')">{{ t("sites.retry") }}</button>
    </p>
    <ScrollArea class="log-output" type="auto" @wheel="($event.deltaY < 0) && (follow = false)">
      <ol ref="list" tabindex="0" :aria-label="t('logs.entries')">
        <li v-for="(line, index) in matches" :key="index" :data-level="line.level">{{ line.text }}</li>
        <li v-if="!matches.length" class="text-center text-muted-foreground">
          {{ t(lines.length ? "logs.noMatches" : "logs.empty") }}
        </li>
      </ol>
    </ScrollArea>
    <div v-if="confirm" class="log-confirm">
      <p>{{ warning }}</p>
      <Button variant="ghost" :disabled="waiting" @click="confirm = false">{{ t("dialogs.cancel") }}</Button>
      <Button variant="destructive" :disabled="waiting" @click="run('clear')">{{ t("logs.confirm") }}</Button>
    </div>
    <div v-else class="log-tools">
      <button class="text-action mr-auto" :aria-pressed="follow" @click="follow = !follow">
        <Pause v-if="follow" /><Play v-else />{{ t(follow ? "logs.pause" : "logs.resume") }}
      </button>
      <button class="text-action" :disabled="waiting || !matches.length" @click="run('export')">
        <Download />{{ t("logs.export") }}
      </button>
      <button class="text-action" :disabled="waiting" @click="confirm = true">
        <Trash2 />{{ t("logs.clear") }}
      </button>
    </div>
  </div>
</template>

<style scoped>
.log-viewer { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; }
.log-tools, .log-viewer .log-filter { display: flex; align-items: center; flex-direction: row; gap: 8px; }
.log-tools button { font-size: .86rem; white-space: nowrap; }
.log-tools button:disabled { opacity: .55; pointer-events: none; }
.log-filter { position: relative; flex: 1; min-width: 0; }
.log-filter svg { position: absolute; left: 10px; color: var(--muted-foreground); }
.log-viewer .log-filter input {
  background: var(--background);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  font-size: .9rem;
  padding: 7px 8px 7px 34px;
  width: 100%;
}
.log-output {
  background: var(--background);
  border: 1px solid var(--border);
  border-radius: var(--compact-radius);
  height: clamp(160px, 42dvh, 440px);
}
.log-output :deep([data-slot="scroll-area-viewport"] > div) { width: 100%; table-layout: fixed; }
ol { padding: 8px 14px 8px 12px; font-size: .82rem; line-height: 1.6; font-family: Consolas, monospace; user-select: text; }
li { overflow-wrap: anywhere; white-space: pre-wrap; padding: 4px 0; }
li + li { border-top: 1px solid var(--border); }
[data-level="error"] { color: var(--destructive); }
[data-level="warn"] { color: color-mix(in srgb, #cf8619 85%, var(--foreground)); }
.log-confirm p { margin: 0 0 10px; }
.log-confirm button + button { margin-left: 8px; }
</style>
