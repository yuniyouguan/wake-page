/** @file 仅供会话预览使用的网站、端口和运行日志，不启动真实服务。 */
import { defaultCommands, type Site, type SiteLog } from "@/features/sites/types";

/** 新建预览网站使用会话内独立的编号，不复用删除过的端口。 */
export function createPreviewSite(index: number, name: string, folder: string): Site {
  return {
    id: `local-${index}`, name, folder, port: 5200 + index,
    type: "HTML", category: "other", command: defaultCommands.HTML, openMode: "browser", shared: false,
    visitors: 0, views: 0, logs: [],
  };
}

/** 生成本次会话的启动输出。 */
function startLogs(site: Site, time: number, busy = false): SiteLog[] {
  return [
    { time, event: "start", value: site.command },
    { time, event: busy ? "busy" : "ready", value: site.port },
  ];
}

/** 以当前运行列表模拟端口占用，保留失败现场供配置页重试。 */
export function startPreview(site: Site, running: Site[], now: number) {
  const busy = running.some(item => item.port === site.port);
  site.logs.push(...startLogs(site, now, busy));
  site.failedPort = busy ? site.port : undefined;
  if (!busy) site.startedAt = now;
}

/** 结束本次计时并保留历史输出。 */
export function stopPreview(site: Site) {
  site.logs.push({ time: Date.now(), event: "stop", value: site.port });
  site.startedAt = undefined;
}

/** 内置站点按上次使用时间排列。时间偏移均为分钟。 */
export function createPreviewLibrary() {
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

  const sites = [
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
  return { sites, favoriteIds: ["ledger", "compress", "focus", "notes"] };
}
