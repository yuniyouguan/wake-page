/** 趋势和快照共享的访问指标。 */
export const trafficMetrics = ["visitors", "views"] as const;
/** 可排序和切换的访问指标。 */
export type Metric = typeof trafficMetrics[number];

/** 明细以日期为标签，排行额外保留网站 ID，允许站点同名。 */
export type TrafficRow = Record<Metric, number> & { label: string; id?: string };

/** 仅从数据库读取按日聚合的结果。 */
export interface Daily {
  /** 归属网站。 */
  siteId: string;
  /** 本地日期相对今天的差值。 */
  daysAgo: number;
  /** 同一站点当日去重的估计访客数。 */
  visitors: number;
  /** 成功读取网页的次数。 */
  views: number;
}

/** 排行仅使用展示字段，无需读取运行状态或操作网站。 */
export interface TrafficSite {
  /** 聚合依据。 */
  id: string;
  /** 显示名。 */
  name: string;
}

/** 缺失的日期补零，单站与全站沿用同一求和规则。 */
export function trafficTotals(rows: Daily[], daysAgo = 0, siteId?: string) {
  let visitors = 0;
  let views = 0;
  for (const day of rows) {
    if (day.daysAgo !== daysAgo || (siteId && siteId !== day.siteId)) continue;
    visitors += day.visitors;
    views += day.views;
  }
  return { visitors, views };
}
