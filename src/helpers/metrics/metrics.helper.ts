import type { Day, Night } from "../../types/watch";

export const STAGES = [
  { code: 0, id: "awake", name: "Acordado", row: 0 },
  { code: 3, id: "rem", name: "REM", row: 1 },
  { code: 1, id: "light", name: "Leve", row: 2 },
  { code: 2, id: "deep", name: "Profundo", row: 3 },
] as const;

export class MetricsHelper {
  /**
   * The last `count` summaries, oldest first, with bar heights from 0 to 1.
   */
  stepBars(days: Day[], count = 7): { day: Day; height: number }[] {
    const shown = [...days].sort((a, b) => b.timestamp - a.timestamp).slice(0, count).reverse();
    const most = Math.max(1, ...shown.map((d) => d.steps ?? 0));
    return shown.map((day) => ({ day, height: (day.steps ?? 0) / most }));
  }

  /**
   * Share of the time in bed spent in each stage, from 0 to 100.
   */
  sleepShares(night: Night) {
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

  /**
   * What a card with nothing to show says: the data may still come while the watch is connected.
   */
  emptyBadge(connected: boolean) {
    return connected ? "Aguardando dados" : "Sem dados";
  }

  /**
   * Minutes between going to bed and waking up, for a night the watch has not worked out yet.
   */
  inBedMinutes(night: { start: number; end: number }) {
    return Math.round((night.end - night.start) / 60);
  }

  /**
   * How long ago, in words.
   */
  since(then: number, now: number): string {
    const minutes = Math.floor((now - then) / 60_000);
    if (minutes < 1) return "Agora mesmo";
    return minutes < 60 ? `há ${minutes} min` : `há ${Math.floor(minutes / 60)} h`;
  }

  /**
   * Stage blocks of a night, with position and width in percent of its length.
   */
  hypnogram(stages: [number, number][]) {
    const total = stages.reduce((sum, [, minutes]) => sum + minutes, 0);
    let elapsed = 0;
    return stages.flatMap(([code, minutes]) => {
      const x = (elapsed / total) * 100;
      elapsed += minutes;
      const known = STAGES.find((s) => s.code === code);
      return known ? [{ stage: known.id, row: known.row, x, width: (minutes / total) * 100 }] : [];
    });
  }

  /**
   * Where each reading of a series sits in a `width` x `height` box, `pad` away from the top and the bottom.
   */
  sparkPoints(values: number[], width: number, height: number, pad = 0): [number, number][] {
    if (values.length < 2) return [];
    const low = Math.min(...values);
    const range = Math.max(...values) - low;
    return values.map((value, i) => {
      const x = (i / (values.length - 1)) * width;
      // a flat series sits in the middle
      const y = range ? height - pad - ((value - low) / range) * (height - 2 * pad) : height / 2;
      return [Math.round(x), Math.round(y)];
    });
  }

  /**
   * SVG polyline points for a series drawn in a `width` x `height` box.
   */
  sparkline(values: number[], width: number, height: number, pad = 0): string {
    return this.sparkPoints(values, width, height, pad).map(([x, y]) => `${x},${y}`).join(" ");
  }

  /**
   * The reading under the pointer, from its position as a share of the width; -1 with no readings.
   */
  nearestIndex(share: number, count: number): number {
    if (count <= 0) return -1;
    return Math.min(count - 1, Math.max(0, Math.round(share * (count - 1))));
  }
}

export const metricsHelper = new MetricsHelper();
