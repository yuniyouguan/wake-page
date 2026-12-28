import type { Issue } from "@/lib/issues";

/** 只有就绪后的实例才有访问地址、启动时间和封面任务。 */
interface Inactive {
  url: null;
  startedAt: null;
  capture: "idle";
}

/** 以原生阶段区分运行状态，错误及运行编号随对应阶段出现。 */
export type Live =
  | (Inactive & { status: "stopped"; runId: null; error: null })
  | (Inactive & { status: "preparing" | "starting" | "stopping"; runId: string; error: null })
  | (Inactive & { status: "failed"; runId: string; error: Issue })
  | {
      status: "running";
      runId: string;
      startedAt: number;
      url: string;
      error: null;
      capture: "idle" | "capturing" | "failed";
    };

export type Status = Live["status"];

/** 启动、打开、停止和重启共用操作队列。 */
export type Action = "open" | "start" | "stop" | "restart";

/** 正在创建服务时允许用户取消本次操作。 */
export function starting(status: Status) {
  return status === "preparing" || status === "starting";
}
