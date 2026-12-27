import type { Site } from "@/features/sites/types";

/** 固定的历史变化幅度，以今天为基准，切换周期不改变相同日期的数字。 */
const trafficFactors = [1, .78, .94, .62, .53, .68, .39, .56, .72, .9, .74, .48, .51, .66, .52,
  .39, .59, .42, .35, .56, .43, .6, .68, .44, .31, .28, .41, .39, .3, .22];

/** 在有真实每日统计之前，按固定系数生成单个站点的历史读数。 */
export function dailyTraffic(site: Site, daysAgo: number) {
  const factor = trafficFactors[daysAgo];
  const viewScale = 1 + .17 * Math.sin(daysAgo);
  return {
    visitors: Math.round(site.visitors * factor),
    views: Math.round(site.views * factor * viewScale),
  };
}
