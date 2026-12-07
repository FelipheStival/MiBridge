import { beforeEach, describe, expect, it, vi } from "vitest";
import { migrate } from "../../database/drizzle/migrate/migrate";
import { repositories } from "../../database/repositories";
import { reset } from "../../database/testing/sqlite";
import { useAlarmStore } from "../../stores/alarm/alarmStore";
import type { AlarmRule } from "../../types/alarm";
import { exportSheets, makeBackup, restoreBackup } from "./useDataTransfer";

const written = vi.hoisted(() => new Map<string, string>());
const announced = vi.hoisted(() => ({ history: 0, remembered: 0 }));

vi.mock("../../services/database/database.service", () => import("../../database/testing/sqlite"));
vi.mock("../../services/files/files.service", () => ({ filesService: { writeDownload: async (name: string, content: string) => void written.set(name, content) } }));
vi.mock("../../services/alarm/alarm.service", () => ({
  alarmService: { saveAlarmState: async () => {}, setTrayAlert: async () => {}, announceAlarmsChanged: async () => {} },
}));
vi.mock("../../services/history/history.service", () => ({ historyService: { announceHistory: async () => void announced.history++ } }));
vi.mock("../../services/watch/watch.service", () => ({
  watchService: { getSavedWatch: async () => ({ address: "AA:BB:CC:00:12:34", name: "Teste" }), rememberHistory: async () => void announced.remembered++ },
}));

const watch = { address: "AA:BB:CC:00:12:34", name: "Teste" };
const rule: AlarmRule = { id: "r1", metric: "spo2", op: "below", threshold: 92, intervalMinutes: 30, enabled: true };
const now = Math.floor(Date.now() / 1000);

const spo2 = (id: number, at: number) =>
  repositories.activity.saveActivityFile(watch, { fileId: [id, 0, 0, 0, 0, 0, 0], recordedAt: at, receivedAt: at, content: [id], ready: true, data: { kind: "spo2", readings: [[at, 97]] } });

beforeEach(async () => {
  written.clear();
  announced.history = announced.remembered = 0;
  useAlarmStore.setState({ rules: [], history: [], unread: 0 });
  reset();
  await migrate();
});

describe("backup e exportação", () => {
  it("o backup leva o banco e os alarmes, num arquivo .mibridge", async () => {
    await spo2(1, now);
    useAlarmStore.setState({ rules: [rule] });
    const name = await makeBackup();
    expect(name).toMatch(/^MiBridge-\d{4}-\d{2}-\d{2}-\d{6}\.mibridge$/);
    const saved = JSON.parse(written.get(name)!);
    expect(saved.spo2).toHaveLength(1);
    expect(saved.alarms.rules).toEqual([rule]);
  });

  it("restaurar junta histórico e alarmes e avisa as janelas e o módulo", async () => {
    await spo2(1, now);
    useAlarmStore.setState({ rules: [rule] });
    const content = written.get(await makeBackup())!;
    reset();
    await migrate();
    useAlarmStore.setState({ rules: [{ ...rule, id: "r2" }] });

    expect(await restoreBackup(content)).toEqual({ days: 0, nights: 0, spo2: 1, workouts: 0, faces: 0, alarms: 1 });
    expect(useAlarmStore.getState().rules.map((r) => r.id)).toEqual(["r2", "r1"]);
    expect(announced).toEqual({ history: 1, remembered: 1 });
    // de novo: nada novo
    expect(await restoreBackup(content)).toMatchObject({ spo2: 0, alarms: 0 });
    expect(useAlarmStore.getState().rules).toHaveLength(2);
  });

  it("um arquivo que não é backup não muda nada", async () => {
    await expect(restoreBackup("oi")).rejects.toThrow("não é um backup");
    expect(announced.history).toBe(0);
  });

  it("exporta só o período pedido, uma planilha por arquivo", async () => {
    await spo2(1, now);
    await spo2(2, now - 40 * 86400);
    const [name, ...others] = await exportSheets(30);
    expect(others).toEqual([]);
    expect(name).toMatch(/^MiBridge-.*-spo2\.csv$/);
    expect(written.get(name)!.trim().split("\r\n")).toHaveLength(2);
    written.clear();
    await exportSheets(null);
    expect([...written.values()][0].trim().split("\r\n")).toHaveLength(3);
  });
});
