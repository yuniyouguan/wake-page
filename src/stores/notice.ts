import { useTimeoutFn } from "@vueuse/core";
import { defineStore } from "pinia";
import { ref } from "vue";
import { explain } from "@/lib/issues";

/** 跨页面显示菜单、快捷启动等没有常驻反馈区域的操作结果。 */
export const useNoticeStore = defineStore("notice", () => {
  /** 最近一次完成或失败的说明。 */
  const message = ref("");
  /** 错误使用较长的停留时间。 */
  const failure = ref(false);
  /** 新消息到达时重新开始计时。 */
  const { start } = useTimeoutFn(() => { message.value = ""; }, 5500, { immediate: false });

  /** 仅在结果明确后显示，连续操作时保留最后一次说明。 */
  function show(text: string, failed = false) {
    failure.value = failed;
    message.value = text;
    start();
  }

  /** 原生服务的错误都按当前语言显示。 */
  function report(cause: unknown) {
    show(explain(cause), true);
  }

  return { message, failure, show, report };
});
