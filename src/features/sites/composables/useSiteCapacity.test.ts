import { expect, it } from "vitest";
import { fitSiteRows } from "@/features/sites/composables/useSiteCapacity";

it("列表先分配余量，刚好够下一行时再增加容量", () => {
  // 原先窗口跨过 840px 时，可用空间从 586px 增至 587px，反而少一行。
  for (let available = 586; available < 616; available++) {
    const { rows, height } = fitSiteRows(available, 44);
    expect(rows).toBe(13);
    expect(height * rows).toBeCloseTo(available);
  }
  expect(fitSiteRows(616, 44)).toEqual({ rows: 14, height: 44 });
});

it("网格只为相邻行留间距，最后一行不多扣一次", () => {
  expect(fitSiteRows(551, 176, 12).rows).toBe(2);
  expect(fitSiteRows(552, 176, 12)).toEqual({ rows: 3, height: 176 });
});
