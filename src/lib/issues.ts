import { i18n } from "@/i18n";

/** 原生业务错误的稳定代码与默认恢复建议。 */
export interface Issue {
  /** 对应本地语言包的键。 */
  code: string;
  /** 当前客户端尚未识别的新错误也能给出明确说明。 */
  message: string;
}

/** 统一翻译后端可预期的错误，不直接显示底层 IPC 和文件路径。 */
export function explain(cause: unknown): string {
  const { t, te } = i18n.global;
  const error = cause as Partial<Issue> | null;
  if (!error?.code) return t("errors.UNKNOWN");
  const key = "errors." + error.code;
  return te(key) ? t(key) : error.message ?? t("errors.UNKNOWN");
}
