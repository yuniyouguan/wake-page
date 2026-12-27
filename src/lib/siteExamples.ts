/** @file 静态工作台和网站库共享的示例项目与会话数据。 */

/** 管理页的分类筛选和编辑表单使用同一组选项。 */
export const categories = ["tools", "life", "design", "other"] as const;

/** 配置选项和类型由同一份默认命令表决定，HTML 使用内置服务。 */
export const defaultCommands = { HTML: "", Vue: "pnpm dev", React: "npm run dev" } as const;

/** 单条模拟运行记录，端口和命令保留事件发生时的值。 */
export interface SiteLog {
  /** 事件时间。 */
  time: number;
  /** 启动输出、就绪、端口冲突或停止。 */
  event: "start" | "ready" | "busy" | "stop";
  /** 启动命令或端口。 */
  value: string | number;
}

/** 网页项目的静态预览模型，不访问文件系统或启动服务。 */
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
  /** 示例识别结果。 */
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

/** 固定的历史变化幅度，以今天为基准，切换周期不改变相同日期的数字。 */
const trafficFactors = [1, .78, .94, .62, .53, .68, .39, .56, .72, .9, .74, .48, .51, .66, .52,
  .39, .59, .42, .35, .56, .43, .6, .68, .44, .31, .28, .41, .39, .3, .22];

/** 工作台和趋势图共用统计口径。每个网站先取整再求和，保证全站数值与各站明细一致。 */
export function trafficTotals(sites: Site[], daysAgo = 0) {
  const factor = trafficFactors[daysAgo];
  const viewScale = 1 + .17 * Math.sin(daysAgo);
  let visitors = 0;
  let views = 0;
  for (const site of sites) {
    visitors += Math.round(site.visitors * factor);
    views += Math.round(site.views * factor * viewScale);
  }
  return { visitors, views };
}

/** 生成本次会话的启动输出。 */
export function startLogs(site: Site, time: number, busy = false): SiteLog[] {
  return [
    { time, event: "start", value: site.command },
    { time, event: busy ? "busy" : "ready", value: site.port },
  ];
}

/** 内置站点按上次使用时间排列。时间偏移均为分钟。 */
export function exampleSites(): Site[] {
  const now = Date.now();

  /** 把演示数据换算到本次预览的时钟，保持运行时长与日志一致。 */
  function example(
    id: string, type: Site["type"], category: Site["category"], port: number,
    visitors: number, views: number, lastUsed: number, uptime?: number,
  ): Site {
    const site: Site = {
      id, type, category, port, visitors, views, command: defaultCommands[type],
      folder: "D:\\Websites\\" + id, preview: "/previews/" + id + ".webp",
      lastUsed: now - lastUsed * 60000, openMode: "browser", shared: false, logs: [],
    };
    if (uptime !== undefined) {
      site.startedAt = now - uptime * 60000;
      site.logs = startLogs(site, site.startedAt);
    }
    return site;
  }

  return [
    example("alps", "HTML", "life", 5174, 8, 40, 2),
    example("ledger", "Vue", "life", 5173, 7, 35, 8, 84),
    example("moodboard", "React", "design", 3000, 4, 25, 13),
    example("compress", "HTML", "tools", 8080, 3, 18, 21, 36),
    example("focus", "Vue", "tools", 5175, 2, 12, 53),
    example("books", "React", "life", 5176, 1, 8, 136),
    example("weather", "Vue", "life", 5177, 1, 7, 175),
    example("notes", "HTML", "tools", 5178, 1, 6, 240),
    example("music", "React", "life", 5179, 1, 5, 405),
    example("planner", "Vue", "tools", 5180, 0, 0, 1660),
    example("palette", "HTML", "design", 5181, 0, 0, 3230),
    example("recipes", "React", "life", 5182, 0, 0, 5760),
  ];
}
