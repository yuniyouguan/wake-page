import type { Site } from "@/features/sites/types";
import { dailyTraffic } from "@/mocks/traffic";

/** 访问趋势图可选的统计口径。 */
export const trafficMetrics = ["visitors", "views"] as const;
/** 统计卡与趋势图共用指标类型。 */
export type Metric = typeof trafficMetrics[number];

/** 统计卡与趋势图共用每日汇总，保证全站的数值等于各站读数之和。 */
export function trafficTotals(sites: Site[], daysAgo = 0) {
  let visitors = 0;
  let views = 0;
  for (const site of sites) {
    const day = daysAgo === 0 ? site : dailyTraffic(site, daysAgo);
    visitors += day.visitors;
    views += day.views;
  }
  return { visitors, views };
}
