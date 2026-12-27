import type { Issue } from "@/lib/issues";

/** 桌面和 AI 可以观察到的同一组服务阶段。 */
export type Status = "stopped" | "preparing" | "starting" | "running" | "stopping" | "failed";

/** 实例状态只来自当前进程，重启不恢复过期句柄。 */
export interface Live {
  /** 只有运行阶段可以打开网址。 */
  status: Status;
  /** 最近一次运行的标识。 */
  runId: string | null;
  /** 本次服务就绪时间，毫秒。 */
  startedAt: number | null;
  /** 由托管服务提供，允许入口位于子目录。 */
  url: string | null;
  /** 启动或运行失败的恢复建议。 */
  error: Issue | null;
  /** 等待截图或正在处理图片。 */
  capturing: boolean;
  /** 上一次截图未能写入，不影响正常访问。 */
  coverFailed: boolean;
}

/** 启动、打开、停止和重启共用操作队列。 */
export type Action = "open" | "start" | "stop" | "restart";

/** 正在创建服务时允许用户取消本次操作。 */
export function starting(status: Status) {
  return status === "preparing" || status === "starting";
}
