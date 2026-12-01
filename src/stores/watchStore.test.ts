import { beforeEach, describe, expect, it } from "vitest";
import type { Day, Night } from "../types/watch";
import { initialWatchData, useWatchStore } from "./watchStore";

const store = () => useWatchStore.getState();
const noon = (date: number) => new Date(2026, 10, date, 12).getTime() / 1000;
const day = (timestamp: number, steps: number): Day => ({
  timestamp,
  steps,
  activeCalories: null,
  calories: null,
  standingHours: null,
  heartResting: null,
  heartMin: null,
  heartMax: null,
  heartAvg: null,
  stressAvg: null,
  spo2Avg: null,
});
const night = (start: number, total: number): Night => ({ start, end: start + 1, total, awake: 0, light: 0, rem: 0, deep: 0, stages: [] });

beforeEach(() => useWatchStore.setState(initialWatchData));

describe("watch store", () => {
  it("keeps one entry per device and does not lose a known name", () => {
    store().apply({ kind: "found", address: "a", name: "Relógio" });
    store().apply({ kind: "found", address: "b", name: "Fone" });
    store().apply({ kind: "found", address: "a", name: "" });
    expect(store().devices).toEqual([
      { address: "b", name: "Fone" },
      { address: "a", name: "Relógio" },
    ]);
  });

  it("tracks scanning and keeps an earlier error when the scan ends cleanly", () => {
    store().fail("antes");
    store().startScan();
    expect([store().scanning, store().error]).toEqual([true, null]);
    store().fail("falhou");
    store().apply({ kind: "scanDone", error: null });
    expect([store().scanning, store().error]).toEqual([false, "falhou"]);
  });

  it("clears the live readings, but not the history, when connecting again", () => {
    store().startScan();
    store().apply({ kind: "battery", level: 30, charging: false });
    store().apply({ kind: "stats", steps: 0, calories: 0, heartRate: 80, standingHours: null });
    store().apply({ kind: "device", model: "M", firmware: "1", serial: "S" });
    store().apply({ kind: "day", ...day(noon(30), 10) });
    store().apply({ kind: "status", state: "connecting", error: null });
    const { battery, stats, info, scanning, days, status } = store();
    expect({ battery, stats, info, scanning, status }).toEqual({
      battery: null,
      stats: null,
      info: null,
      scanning: false,
      status: "connecting",
    });
    expect(days).toHaveLength(1);
  });

  it("remembers the charging state when a battery reading omits it", () => {
    store().apply({ kind: "battery", level: 30, charging: true });
    store().apply({ kind: "battery", level: 31, charging: null });
    expect(store().battery).toEqual({ level: 31, charging: true });
  });

  it("collects the last 60 live heart readings and starts over on a new connection", () => {
    const beat = (heartRate: number) =>
      store().apply({ kind: "stats", steps: 0, calories: 0, heartRate, standingHours: null });
    beat(0);
    for (let i = 1; i <= 61; i++) beat(i);
    expect(store().heartHistory).toHaveLength(60);
    expect([store().heartHistory[0], store().heartHistory.at(-1)]).toEqual([2, 61]);
    store().apply({ kind: "status", state: "connecting", error: null });
    expect(store().heartHistory).toEqual([]);
  });

  it("marks a sync only for data that comes from the watch", () => {
    // files saved earlier are shown while disconnected
    store().apply({ kind: "day", ...day(noon(30), 1) });
    expect(store().lastSync).toBeNull();
    store().apply({ kind: "status", state: "authenticated", error: null });
    expect(store().lastSync).toBeGreaterThan(0);
    useWatchStore.setState({ lastSync: 1 });
    store().apply({ kind: "sleep", ...night(1, 1) });
    expect(store().lastSync).toBeGreaterThan(1);
  });

  it("forgets every reading of a removed watch", () => {
    store().apply({ kind: "battery", level: 30, charging: false });
    store().apply({ kind: "day", ...day(noon(30), 100) });
    store().apply({ kind: "sleep", ...night(1000, 300) });
    store().apply({ kind: "spo2", timestamp: 100, value: 96 });
    store().forget();
    const { battery, days, nights, spo2, heartHistory, lastSync } = store();
    expect({ battery, days, nights, spo2, heartHistory, lastSync }).toEqual({
      battery: null, days: [], nights: [], spo2: [], heartHistory: [], lastSync: null,
    });
  });

  it("limits the log to 2000 lines", () => {
    for (let i = 0; i < 2001; i++) store().apply({ kind: "log", time: "t", text: String(i) });
    expect(store().log).toHaveLength(2000);
    expect(store().log[0].text).toBe("1");
  });

  it("shows one summary per date, the latest one, newest date first", () => {
    for (const item of [day(noon(30), 100), day(noon(28), 5), day(noon(30) + 60, 120), day(noon(30) - 60, 90)])
      store().apply({ kind: "day", ...item });
    expect(store().days.map((d) => d.steps)).toEqual([120, 5]);
  });

  it("keeps each SpO2 measurement once, newest first", () => {
    for (const [timestamp, value] of [[100, 96], [300, 99], [100, 96], [200, 97]])
      store().apply({ kind: "spo2", timestamp, value });
    expect(store().spo2.map((r) => r.value)).toEqual([99, 97, 96]);
  });

  it("follows an update asked by the user until the data arrives", () => {
    store().apply({ kind: "status", state: "authenticated", error: null });
    store().startUpdate();
    // the quiet reconnection reports only its end: that is not the data yet
    store().apply({ kind: "status", state: "authenticated", error: null });
    expect(store().update).toBe("running");
    store().apply({ kind: "updated" });
    expect(store().update).toBe("done");
    store().endUpdate("idle");
    expect(store().update).toBe("idle");
  });

  it("reports a failed update and ignores confirmations nobody waits for", () => {
    for (const event of [
      { kind: "status", state: "negotiating", error: "Não consegui reconectar" },
      { kind: "status", state: "disconnected", error: null },
    ] as const) {
      store().startUpdate();
      store().apply(event);
      expect(store().update).toBe("failed");
    }
    store().endUpdate("idle");
    store().apply({ kind: "updated" });
    expect(store().update).toBe("idle");
  });

  it("drops old readings and the in-memory log after a cleaning", () => {
    store().apply({ kind: "day", ...day(noon(10), 5) });
    store().apply({ kind: "day", ...day(noon(30), 100) });
    store().apply({ kind: "sleep", ...night(noon(10), 300) });
    store().apply({ kind: "sleep", ...night(noon(29), 400) });
    store().apply({ kind: "spo2", timestamp: noon(10), value: 95 });
    store().apply({ kind: "spo2", timestamp: noon(30), value: 97 });
    store().apply({ kind: "log", time: "10:00", text: "x" });
    store().apply({ kind: "pruned", before: noon(23) });
    expect(store().days.map((d) => d.steps)).toEqual([100]);
    expect(store().nights.map((n) => n.total)).toEqual([400]);
    expect(store().spo2.map((r) => r.value)).toEqual([97]);
    expect(store().log).toEqual([]);
    expect(store().rows).toEqual([]);
  });

  it("keeps the longest version of each night, newest first", () => {
    for (const item of [night(1000, 300), night(5000, 100), night(1000, 500), night(1000, 200)])
      store().apply({ kind: "sleep", ...item });
    expect(store().nights.map((n) => [n.start, n.total])).toEqual([
      [5000, 100],
      [1000, 500],
    ]);
  });
});
