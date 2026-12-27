/** @file 工作台、网站管理与预览数据共用的网站模型。 */

/** 管理页的分类筛选和编辑表单使用同一组选项。 */
export const categories = ["tools", "life", "design", "other"] as const;

/** 配置选项和类型由同一份默认命令表决定，HTML 使用内置服务。 */
export const defaultCommands = { HTML: "", Vue: "pnpm dev", React: "npm run dev" } as const;

/** 单条运行记录，端口和命令保留事件发生时的值。 */
export interface SiteLog {
  /** 事件时间。 */
  time: number;
  /** 启动输出、就绪、端口冲突或停止。 */
  event: "start" | "ready" | "busy" | "stop";
  /** 启动命令或端口。 */
  value: string | number;
}

/** 界面使用的网站快照，包含配置、运行状态和今日统计。 */
export interface Site {
  /** 当前会话中唯一的网站标识。 */
  id: string;
  /** 自定义名称，缺省时随语言包切换。 */
  name?: string;
  /** 随应用打包的封面，新建网站没有快照。 */
  preview?: string;
  /** 用户填写或示例提供的项目目录。 */
  folder: string;
  /** 网站归类。 */
  category: typeof categories[number];
  /** 网站运行类型。 */
  type: keyof typeof defaultCommands;
  /** HTML 使用内置服务，其他项目显示可编辑的示例命令。 */
  command: string;
  /** 启动端口。 */
  port: number;
  /** 默认浏览器或独立应用窗口。 */
  openMode: "browser" | "window";
  /** 是否在预览中开启局域网访问。 */
  shared: boolean;
  /** 最后一次使用的时间，新添加的网站可以尚未启动。 */
  lastUsed?: number;
  /** 本次运行的开始时间，未运行时为空。 */
  startedAt?: number;
  /** 最近一次启动冲突的端口，重试成功后清除。 */
  failedPort?: number;
  /** 仅保留本次预览中的输出。 */
  logs: SiteLog[];
  /** 今日估算访客数。 */
  visitors: number;
  /** 今日浏览量。 */
  views: number;
}

/** 配置表单只提交可编辑字段，保存时保留运行状态、统计和日志。 */
export type SiteSettingsDraft = Required<Pick<Site,
  "name" | "folder" | "category" | "port" | "command" | "openMode" | "type"
>>;
