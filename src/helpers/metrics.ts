import type { Day, Night } from "../types/watch";

/** The last `count` summaries, oldest first, with bar heights from 0 to 1. */
export function stepBars(days: Day[], count = 7): { day: Day; height: number }[] {
  const shown = [...days].sort((a, b) => b.timestamp - a.timestamp).slice(0, count).reverse();
  const most = Math.max(1, ...shown.map((d) => d.steps ?? 0));
  return shown.map((day) => ({ day, height: (day.steps ?? 0) / most }));
}

/** Share of the time in bed spent in each stage, from 0 to 100. */
export function sleepShares(night: Night) {
  const inBed = night.total + night.awake;
  const share = (minutes: number) => (inBed ? Math.round((minutes / inBed) * 100) : 0);
  return {
    deep: share(night.deep),
    light: share(night.light),
    rem: share(night.rem),
    awake: share(night.awake),
    efficiency: share(night.total),
  };
}

export function since(then: number, now: number): string {
  const minutes = Math.floor((now - then) / 60_000);
  if (minutes < 1) return "Agora mesmo";
  return minutes < 60 ? `há ${minutes} min` : `há ${Math.floor(minutes / 60)} h`;
}

/** Sleep stages as the watch numbers them, with their row in the chart (top to bottom). */
export const STAGES = [
  { code: 0, id: "awake", name: "Acordado", row: 0 },
  { code: 3, id: "rem", name: "REM", row: 1 },
  { code: 1, id: "light", name: "Leve", row: 2 },
  { code: 2, id: "deep", name: "Profundo", row: 3 },
] as const;

/** Stage blocks of a night, with position and width in percent of its length. */
export function hypnogram(stages: [number, number][]) {
  const total = stages.reduce((sum, [, minutes]) => sum + minutes, 0);
  let elapsed = 0;
  return stages.flatMap(([code, minutes]) => {
    const x = (elapsed / total) * 100;
    elapsed += minutes;
    const known = STAGES.find((s) => s.code === code);
    return known ? [{ stage: known.id, row: known.row, x, width: (minutes / total) * 100 }] : [];
  });
}

/** SVG polyline points for a series drawn in a `width` x `height` box. */
export function sparkline(values: number[], width: number, height: number): string {
  if (values.length < 2) return "";
  const low = Math.min(...values);
  const range = Math.max(...values) - low;
  return values
    .map((value, i) => {
      const x = (i / (values.length - 1)) * width;
      // a flat series sits in the middle
      const y = range ? height - ((value - low) / range) * height : height / 2;
      return `${Math.round(x)},${Math.round(y)}`;
    })
    .join(" ");
}
