import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ActivityData, ActivityFile } from "../../../types/export";
import { db } from "../../drizzle/connection/connection";
import { migrate } from "../../drizzle/migrate/migrate";
import { activityFiles, watches } from "../../drizzle/schemas";
import { reset } from "../../testing/sqlite";
import { repositories } from "..";

vi.mock("../../../services/database/database.service", () => import("../../testing/sqlite"));

const watch = { address: "AA:BB:CC:00:12:34", name: "Relógio de teste" };
const DAY = 1_796_150_000;
let next = 0;
const file = (data: ActivityData, recordedAt = DAY): ActivityFile => ({
  fileId: [++next, 0, 0, 0, 0, 0, 0], recordedAt, receivedAt: recordedAt + 60, content: [next, 255], ready: true, data,
});
const day = (steps: number) => ({
  kind: "day" as const, steps, activeCalories: null, calories: null, standingHours: null, heartResting: 60,
  heartMin: null, heartMax: null, heartAvg: null, stressAvg: null, spo2Avg: null,
});
const night = { start: 100, end: 700, total: 50, awake: 1, light: 2, rem: 3, deep: 4, stages: [[1, 50]] as [number, number][] };

async function fill() {
  for (const f of [
    file(day(100)),
    file({ kind: "sleep", nights: [night], pending: null }),
    file({ kind: "sleep", nights: [], pending: { start: 90_000, end: 90_600 } }),
    file({ kind: "spo2", readings: [[10, 97], [20, 98]] }),
    file({ kind: "workout", start: 50, end: 53, sport: 8, heart: [80, 0, 90] }),
    file({ kind: "workoutSummary", start: 50, end: 53, sport: 8, sportCode: 900, activeSeconds: 3, calories: 1, caloriesTotal: 2, heartAvg: 80, heartMax: 90, heartMin: 70 }),
  ])
    await repositories.activity.saveActivityFile(watch, f);
  await repositories.faces.saveFace({ id: "990000000001", name: "Meu", bin: [1, 2, 3], previewPng: btoa("png") }, 100);
}

const empty = async () => {
  reset();
  await migrate();
};

beforeEach(empty);

describe("backup do banco", () => {
  it("restaurar num banco vazio traz tudo de volta, igual", async () => {
    await fill();
    const before = await repositories.backup.read(1000);
    await empty();
    expect(await repositories.backup.restore(before)).toEqual({ days: 1, nights: 1, spo2: 2, workouts: 1, faces: 1 });
    expect(await repositories.backup.read(1000)).toEqual(before);
  });

  it("restaurar por cima não duplica nem conta o que já existia", async () => {
    await fill();
    const backup = await repositories.backup.read(1000);
    expect(await repositories.backup.restore(backup)).toEqual({ days: 0, nights: 0, spo2: 0, workouts: 0, faces: 0 });
    expect(await repositories.backup.read(1000)).toEqual(backup);
  });

  it("junta com o que veio depois do backup, sem apagar nada nem voltar a um dado mais velho", async () => {
    await repositories.activity.saveActivityFile(watch, file(day(100)));
    const old = await repositories.backup.read(1000);
    await repositories.activity.saveActivityFile({ ...watch, name: "Novo nome" }, file(day(500), DAY + 100));
    await repositories.backup.restore(old);
    const now = await repositories.backup.read(1000);
    expect(now.days.map((d) => d.steps)).toEqual([500]);
    expect(now.watches).toEqual([{ address: watch.address, name: "Novo nome" }]);
    expect(await db.select().from(activityFiles)).toHaveLength(2);
    expect(await db.select().from(watches)).toHaveLength(1);
  });
});
