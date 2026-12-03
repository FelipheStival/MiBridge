import { beforeEach, describe, expect, it, vi } from "vitest";
import { initialWatchData, useWatchStore } from "../../../stores/watch/watchStore";
import type { ActivityData, ActivityFile } from "../../../types/export";
import { migrate } from "../../drizzle/migrate/migrate";
import { reset } from "../../testing/sqlite";
import { repositories } from "..";

vi.mock("../../../services/database/database.service", () => import("../../testing/sqlite"));

const watch = { address: "AA:BB:CC:00:12:34", name: "Relógio de teste" };
let next = 0;
const save = (data: ActivityData, recordedAt = 1_796_150_000) =>
  repositories.activity.saveActivityFile(watch, { fileId: [++next, 0, 0, 0, 0, 0, 0], recordedAt, receivedAt: recordedAt, content: [next], ready: true, data } as ActivityFile);

beforeEach(async () => {
  reset();
  await migrate();
  useWatchStore.setState(initialWatchData);
});

const show = async (address = watch.address) => (await repositories.history.loadHistory(address)).forEach(useWatchStore.getState().apply);

describe("histórico lido do banco", () => {
  it("monta na tela o mesmo que os arquivos trouxeram", async () => {
    await save({ kind: "day", steps: 57, activeCalories: 27, calories: 900, standingHours: 1, heartResting: null, heartMin: 68, heartMax: 109, heartAvg: 76, stressAvg: null, spo2Avg: null });
    await save({ kind: "sleep", nights: [{ start: 100, end: 700, total: 10, awake: 0, light: 5, rem: 2, deep: 3, stages: [[1, 5], [2, 3], [3, 2]] }], pending: null });
    await save({ kind: "sleep", nights: [], pending: { start: 9000, end: 9900 } });
    await save({ kind: "workout", start: 50, end: 53, sport: 8, heart: [0, 80, 81] });
    await save({ kind: "workoutSummary", start: 50, end: 53, sport: 8, sportCode: 900, activeSeconds: 3, calories: 1, caloriesTotal: 2, heartAvg: 80, heartMax: 90, heartMin: 70 });
    await save({ kind: "spo2", readings: [[10, 97], [20, 98]] });
    await show();
    const state = useWatchStore.getState();
    expect(state.days).toMatchObject([{ timestamp: 1_796_150_000, steps: 57, heartMin: 68, heartResting: null }]);
    expect(state.nights).toMatchObject([{ start: 100, end: 700, total: 10, deep: 3, stages: [[1, 5], [2, 3], [3, 2]] }]);
    expect(state.pendingNight).toEqual({ start: 9000, end: 9900 });
    expect(state.workouts).toMatchObject([{ start: 50, end: 53, sport: 8, heart: [0, 80, 81], summary: { sportCode: 900, activeSeconds: 3, heartMax: 90 } }]);
    expect(state.spo2).toMatchObject([{ timestamp: 20, value: 98 }, { timestamp: 10, value: 97 }]);
    // ler o histórico não é uma sincronização
    expect(state.lastSync).toBeNull();
  });

  it("treino só com o resumo não ganha uma linha de batimentos", async () => {
    await save({ kind: "workoutSummary", start: 50, end: 53, sport: 8, sportCode: 900, activeSeconds: 3, calories: 1, caloriesTotal: 2, heartAvg: 80, heartMax: 90, heartMin: 70 });
    await show();
    expect(useWatchStore.getState().workouts).toMatchObject([{ start: 50, heart: [], summary: { sportCode: 900 } }]);
  });

  it("não mostra o histórico de outro relógio", async () => {
    await save({ kind: "spo2", readings: [[10, 97]] });
    expect(await repositories.history.loadHistory("outro")).toEqual([]);
  });
});

describe("o que o módulo do Bluetooth precisa saber", () => {
  it("os arquivos que já temos, o conteúdo só das noites, e o resumo da barra de menus", async () => {
    const day = (steps: number) => ({ kind: "day" as const, steps, activeCalories: null, calories: null, standingHours: null, heartResting: null, heartMin: null, heartMax: null, heartAvg: null, stressAvg: null, spo2Avg: null });
    const night = (start: number, total: number) => ({ kind: "sleep" as const, nights: [{ start, end: start + 600, total, awake: 0, light: total, rem: 0, deep: 0, stages: [] }], pending: null });
    await save(day(10), 100);
    await save(day(57), 1_796_150_000);
    await save(night(100, 30), 200);
    await save(night(9000, 40), 300);
    // o tipo do arquivo é o último byte do id; 16 é sono
    await repositories.activity.saveActivityFile(watch, { fileId: [9, 0, 0, 0, 0xf4, 2, 32], recordedAt: 400, receivedAt: 401, content: [5, 6], ready: false, data: { kind: "unknown" } });
    const known = await repositories.history.loadKnown(watch.address, 500);
    expect(known.files).toHaveLength(5);
    expect(known.files.filter((f) => f.night)).toEqual([{ fileId: [9, 0, 0, 0, 0xf4, 2, 32], receivedAt: 401, night: [5, 6] }]);
    expect(known.hasSpo2).toBe(false);
    expect(known.day).toEqual([1_796_150_000, 57]);
    expect(known.night).toEqual([9000, 40]);
    await save({ kind: "spo2", readings: [[10, 97]] });
    expect((await repositories.history.loadKnown(watch.address)).hasSpo2).toBe(true);
  });

  it("não manda os arquivos antigos, que o relógio nem pede mais; o histórico fica no banco", async () => {
    const now = 1_796_150_000;
    await save({ kind: "unknown" }, now - 31 * 86_400);
    await save({ kind: "unknown" }, now - 86_400);
    expect((await repositories.history.loadKnown(watch.address, now)).files).toHaveLength(1);
  });

  it("sem relógio no banco, não há nada", async () => {
    expect(await repositories.history.loadKnown("outro")).toEqual({ files: [], hasSpo2: false, day: null, night: null });
  });
});
