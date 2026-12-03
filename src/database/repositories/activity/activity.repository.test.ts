import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ActivityData, ActivityFile } from "../../../types/export";
import { db } from "../../drizzle/connection/connection";
import { migrate } from "../../drizzle/migrate/migrate";
import { activityFiles, dailySummaries, sleepNights, sleepStages, spo2Readings, watches, watchFaces, workouts } from "../../drizzle/schemas";
import { reset } from "../../testing/sqlite";
import { repositories } from "..";

vi.mock("../../../services/database/database.service", () => import("../../testing/sqlite"));

const watch = { address: "AA:BB:CC:00:12:34", name: "Relógio de teste" };
const DAY = 1_796_150_000;
let next = 0;
const file = (data: ActivityData, recordedAt = DAY): ActivityFile => ({
  fileId: [++next, 0, 0, 0, 0, 0, 0],
  recordedAt,
  receivedAt: recordedAt + 60,
  content: [next, 255],
  ready: true,
  data,
});
const day = (steps: number) => ({
  kind: "day" as const, steps, activeCalories: null, calories: null, standingHours: null, heartResting: 60,
  heartMin: null, heartMax: null, heartAvg: null, stressAvg: null, spo2Avg: null,
});
const night = (total: number) => ({ start: 100, end: 700, total, awake: 1, light: 2, rem: 3, deep: 4, stages: [[1, total]] as [number, number][] });
const summary = { kind: "workoutSummary" as const, start: 50, end: 53, sport: 8, sportCode: 900, activeSeconds: 3, calories: 1, caloriesTotal: 2, heartAvg: 80, heartMax: 90, heartMin: 70 };

beforeEach(async () => {
  reset();
  await migrate();
});

const save = async (...files: ActivityFile[]) => {
  for (const f of files) await repositories.activity.saveActivityFile(watch, f);
};

const nightsOf = async () => (await db.select().from(sleepNights).orderBy(sleepNights.started_at)).map((n) => [n.started_at, n.total_minutes]);
const sleep = (total: number) => file({ kind: "sleep", nights: [night(total)], pending: null });
const pending = (start: number, end: number) => file({ kind: "sleep", nights: [], pending: { start, end } });

describe("gravar um arquivo do relógio", () => {
  it("guarda o original, inclusive o que o app não lê, sem duplicar ao receber de novo", async () => {
    const unknown = file({ kind: "unknown" });
    await save(unknown, { ...unknown, content: [7] });
    expect((await db.select().from(activityFiles)).map((f) => Array.from(f.content))).toEqual([[7]]);
    expect(await db.select().from(watches)).toHaveLength(1);
  });

  it("um resumo por data, o mais novo, em qualquer ordem", async () => {
    await save(file(day(100), DAY), file(day(200), DAY + 100), file(day(50), DAY - 100), file(day(9), DAY - 90_000));
    expect((await db.select().from(dailySummaries).orderBy(dailySummaries.recorded_at)).map((d) => [d.recorded_at, d.steps])).toEqual([[DAY - 90_000, 9], [DAY + 100, 200]]);
  });

  it("uma noite por início, a mais completa, com as fases dela", async () => {
    await save(sleep(30), sleep(50), sleep(40));
    expect(await nightsOf()).toEqual([[100, 50]]);
    expect((await db.select().from(sleepStages)).map((s) => [s.position, s.stage, s.minutes])).toEqual([[0, 1, 50]]);
  });

  it("noite não calculada some quando uma completa cobre o horário, em qualquer ordem", async () => {
    await save(pending(120, 650), pending(9000, 9900), sleep(30), pending(130, 640));
    expect(await nightsOf()).toEqual([[100, 30], [9000, null]]);
  });

  it("junta detalhes e resumo do treino, em qualquer ordem", async () => {
    const details = (heart: number[]) => file({ kind: "workout", start: 50, end: 53, sport: 8, heart });
    await save(file(summary), details([0, 80, 81]), details([0]));
    const [workout, ...rest] = await db.select().from(workouts);
    expect(rest).toEqual([]);
    expect(Array.from(workout.heart_per_second!)).toEqual([0, 80, 81]);
    expect([workout.sport_code, workout.active_seconds, workout.heart_max]).toEqual([900, 3, 90]);
  });

  it("não repete medições de SpO2", async () => {
    await save(file({ kind: "spo2", readings: [[10, 97], [10, 97]] }), file({ kind: "spo2", readings: [[10, 97]] }));
    expect(await db.select().from(spo2Readings)).toEqual([{ watch_id: 1, recorded_at: 10, value: 97 }]);
  });

  it("se algo falhar, nada daquele arquivo fica gravado", async () => {
    const broken = file({ kind: "spo2", readings: [[10, 97], [null as unknown as number, 98]] });
    await expect(repositories.activity.saveActivityFile(watch, broken)).rejects.toThrow();
    expect(await db.select().from(activityFiles)).toEqual([]);
    expect(await db.select().from(spo2Readings)).toEqual([]);
  });

  it("remover o relógio apaga os dados dele e mantém os mostradores", async () => {
    await save(file(day(1)));
    await repositories.faces.saveFace({ id: "990000000001", name: "Meu", bin: [1], previewPng: btoa("p") }, 5);
    await repositories.watch.deleteWatchData(watch.address);
    expect(await db.select().from(watches)).toEqual([]);
    expect(await db.select().from(dailySummaries)).toEqual([]);
    expect(await db.select().from(watchFaces)).toHaveLength(1);
  });
});
