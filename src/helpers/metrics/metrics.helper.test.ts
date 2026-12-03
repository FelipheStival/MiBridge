import { describe, expect, it } from "vitest";
import type { Day, Night } from "../../types/watch";
import { metricsHelper } from "./metrics.helper";

const day = (timestamp: number, steps: number | null) => ({ timestamp, steps }) as Day;

describe("metrics", () => {
  it("draws the newest days oldest first, scaled to the biggest", () => {
    const bars = metricsHelper.stepBars([day(3, 500), day(2, null), day(1, 1000), day(0, 9999)], 3);
    expect(bars.map((b) => [b.day.timestamp, b.height])).toEqual([
      [1, 1],
      [2, 0],
      [3, 0.5],
    ]);
    expect(metricsHelper.stepBars([day(1, 0)])[0].height).toBe(0);
  });

  it("splits the night into stage shares", () => {
    const night: Night = { start: 0, end: 0, total: 150, awake: 50, light: 80, rem: 30, deep: 40, stages: [] };
    expect(metricsHelper.sleepShares(night)).toEqual({ deep: 20, light: 40, rem: 15, awake: 25, efficiency: 75 });
    expect(metricsHelper.sleepShares({ ...night, total: 0, awake: 0, light: 0, rem: 0, deep: 0 }).efficiency).toBe(0);
  });

  it("places each stage on the time line of the night", () => {
    // awake on the top row, deep at the bottom; unknown stages only take time
    expect(metricsHelper.hypnogram([[1, 30], [2, 10], [4, 20], [3, 20], [0, 20]])).toEqual([
      { stage: "light", row: 2, x: 0, width: 30 },
      { stage: "deep", row: 3, x: 30, width: 10 },
      { stage: "rem", row: 1, x: 60, width: 20 },
      { stage: "awake", row: 0, x: 80, width: 20 },
    ]);
    expect(metricsHelper.hypnogram([])).toEqual([]);
  });

  it("describes elapsed time", () => {
    const minute = 60_000;
    expect(metricsHelper.since(0, 30_000)).toBe("Agora mesmo");
    expect(metricsHelper.since(0, 5 * minute)).toBe("há 5 min");
    expect(metricsHelper.since(0, 125 * minute)).toBe("há 2 h");
  });

  it("builds a line from the readings", () => {
    expect(metricsHelper.sparkline([60, 80, 70], 100, 40)).toBe("0,40 50,0 100,20");
    expect(metricsHelper.sparkline([70, 70], 100, 40)).toBe("0,20 100,20");
    expect(metricsHelper.sparkline([70], 100, 40)).toBe("");
  });

  it("keeps the line away from the top and the bottom by the padding", () => {
    expect(metricsHelper.sparkline([60, 80, 70], 100, 40, 6)).toBe("0,34 50,6 100,20");
    expect(metricsHelper.sparkline([70, 70], 100, 40, 6)).toBe("0,20 100,20");
    expect(metricsHelper.sparkPoints([60, 80], 100, 40, 6)).toEqual([[0, 34], [100, 6]]);
  });

  it("finds the reading under the pointer", () => {
    // pointer position as a share of the width, from 0 to 1
    expect(metricsHelper.nearestIndex(0, 5)).toBe(0);
    expect(metricsHelper.nearestIndex(1, 5)).toBe(4);
    expect(metricsHelper.nearestIndex(0.5, 5)).toBe(2);
    expect(metricsHelper.nearestIndex(0.37, 5)).toBe(1);
    // outside the chart, or nothing to find
    expect(metricsHelper.nearestIndex(-0.2, 5)).toBe(0);
    expect(metricsHelper.nearestIndex(1.4, 5)).toBe(4);
    expect(metricsHelper.nearestIndex(0.5, 1)).toBe(0);
    expect(metricsHelper.nearestIndex(0.5, 0)).toBe(-1);
  });
});

describe("inBedMinutes", () => {
  it("is the time between going to bed and waking up, in minutes", () => {
    expect(metricsHelper.inBedMinutes({ start: 1000, end: 1000 + 299 * 60 })).toBe(299);
    expect(metricsHelper.inBedMinutes({ start: 1000, end: 1000 + 90 })).toBe(2);
  });
});

describe("emptyBadge", () => {
  it("promises data only while the watch is connected", () => {
    expect(metricsHelper.emptyBadge(true)).toBe("Aguardando dados");
    expect(metricsHelper.emptyBadge(false)).toBe("Sem dados");
  });
});
