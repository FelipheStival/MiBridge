import { beforeEach, describe, expect, it } from "vitest";
import type { Day, Night } from "../../types/watch";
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

  it("counts what arrives while collecting as a sync", () => {
    store().apply({ kind: "status", state: "collecting", error: null });
    store().apply({ kind: "sleep", ...night(noon(29), 400) });
    expect(store().lastSync).not.toBeNull();
  });

  it("limpar os logs não mexe no histórico", () => {
    store().apply({ kind: "spo2", timestamp: noon(10), value: 95 });
    store().apply({ kind: "log", time: "10:00", text: "x" });
    store().apply({ kind: "logsCleared" });
    expect(store().spo2.map((r) => r.value)).toEqual([95]);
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

  describe("a night the watch has not worked out", () => {
    const pending = (start: number, end: number) => ({ kind: "sleepPending" as const, start, end });

    it("is kept until the finished night arrives", () => {
      store().apply(pending(1000, 1300));
      expect(store().pendingNight).toEqual({ start: 1000, end: 1300 });
      // another night, long before: the pending one stays
      store().apply({ kind: "sleep", ...night(100, 300) });
      expect(store().pendingNight).toEqual({ start: 1000, end: 1300 });
      // the same night, finished: it replaces the pending one
      store().apply({ kind: "sleep", ...night(1000, 280), end: 1290 });
      expect(store().pendingNight).toBeNull();
    });

    it("is not shown when a finished night already covers it, and only the newest is kept", () => {
      store().apply({ kind: "sleep", ...night(1000, 280), end: 1290 });
      store().apply(pending(1000, 1300));
      expect(store().pendingNight).toBeNull();
      store().apply(pending(5000, 5300));
      store().apply(pending(3000, 3300));
      expect(store().pendingNight).toEqual({ start: 5000, end: 5300 });
    });

    it("goes away when the watch is forgotten", () => {
      store().apply(pending(1000, 1300));
      store().apply({ kind: "logsCleared" });
      expect(store().pendingNight).not.toBeNull();
      store().apply(pending(5000, 5300));
      store().forget();
      expect(store().pendingNight).toBeNull();
    });
  });

  describe("workouts", () => {
    const workout = (start: number, heart: number[]) => ({ kind: "workout" as const, start, end: start + heart.length, sport: 8, heart });

    it("keeps one entry per start, the longest one, newest first", () => {
      store().apply(workout(1000, [80, 81]));
      store().apply(workout(5000, [90]));
      store().apply(workout(1000, [80]));
      store().apply(workout(1000, [80, 81, 82]));
      expect(store().workouts.map((w) => [w.start, w.heart.length])).toEqual([
        [5000, 1],
        [1000, 3],
      ]);
    });

    const summary = (start: number) => ({
      kind: "workoutSummary" as const, start, end: start + 61, sport: 8, sportCode: 901, activeSeconds: 61, calories: 3, caloriesTotal: 4, heartAvg: 89, heartMax: 99, heartMin: 80,
    });

    it("joins the summary and the details of a workout, whichever arrives first", () => {
      store().apply(workout(1000, [80, 81]));
      store().apply(summary(1000));
      store().apply(summary(5000));
      store().apply(workout(5000, [90, 91, 92]));
      expect(store().workouts.map((w) => [w.start, w.heart.length, w.summary?.sportCode])).toEqual([
        [5000, 3, 901],
        [1000, 2, 901],
      ]);
      // the details read again from disk do not take the summary away
      store().apply(workout(5000, [90, 91, 92, 93]));
      expect(store().workouts[0].summary?.activeSeconds).toBe(61);
    });

    it("shows a summary that has no details, with no heart readings", () => {
      store().apply(summary(1000));
      expect(store().workouts).toMatchObject([{ start: 1000, end: 1061, sport: 8, heart: [] }]);
    });

    it("keeps them through a log cleaning and drops all when the watch is forgotten", () => {
      store().apply(workout(1000, [80, 81]));
      store().apply(workout(5000, [90, 91]));
      store().apply({ kind: "logsCleared" });
      expect(store().workouts.map((w) => w.start)).toEqual([5000, 1000]);
      store().forget();
      expect(store().workouts).toEqual([]);
    });
  });
});

describe("envio de mostrador", () => {
  const upload = (state: "sending" | "installed" | "failed", percent: number, extra = {}) =>
    ({ kind: "upload", state, percent, id: "", name: "", message: null, ...extra }) as const;

  it("guarda o andamento e mantém o nome durante o envio", () => {
    useWatchStore.setState({ upload: { state: "sending", percent: 0, id: "123", name: "Teste", message: null } });
    store().apply(upload("sending", 40));
    expect(store().upload).toMatchObject({ state: "sending", percent: 40, id: "123", name: "Teste" });
  });

  it("o resultado traz o id e o nome do relógio", () => {
    store().apply(upload("installed", 100, { id: "123", name: "Teste" }));
    expect(store().upload).toMatchObject({ state: "installed", id: "123", name: "Teste" });
  });

  it("a conexão que cai no meio do envio o encerra com erro", () => {
    useWatchStore.setState({ upload: { state: "sending", percent: 30, id: "1", name: "x", message: null } });
    store().apply({ kind: "status", state: "disconnected", error: null });
    expect(store().upload).toMatchObject({ state: "failed" });
    expect(store().upload?.message).toContain("caiu");
  });

  it("um envio já concluído não muda quando o estado muda", () => {
    store().apply(upload("installed", 100, { id: "1", name: "x" }));
    store().apply({ kind: "status", state: "disconnected", error: null });
    expect(store().upload?.state).toBe("installed");
  });
});

describe("mostradores do relógio", () => {
  const faces = [{ id: "1", name: "A", active: true, canDelete: false }];

  it("guarda a lista que o relógio mandou", () => {
    expect(store().faces).toBeNull();
    store().apply({ kind: "faces", faces });
    expect(store().faces).toEqual(faces);
  });

  it("uma nova conexão esquece a lista antiga", () => {
    store().apply({ kind: "faces", faces });
    store().apply({ kind: "status", state: "connecting", error: null });
    expect(store().faces).toBeNull();
  });
});

describe("histórico longo", () => {
  it("carregar um ano de dias não trava a tela", () => {
    useWatchStore.setState({ ...initialWatchData });
    const started = performance.now();
    for (let i = 0; i < 365; i++)
      useWatchStore.getState().apply({ kind: "day", timestamp: 1_700_000_000 + i * 86_400, steps: i, activeCalories: null, calories: null, standingHours: null, heartResting: null, heartMin: null, heartMax: null, heartAvg: null, stressAvg: null, spo2Avg: null });
    expect(useWatchStore.getState().days).toHaveLength(365);
    expect(useWatchStore.getState().days[0].steps).toBe(364);
    expect(performance.now() - started).toBeLessThan(1500);
  }, 60_000);
});
