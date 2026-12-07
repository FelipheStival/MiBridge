import { describe, expect, it } from "vitest";
import type { Backup } from "../../types/backup";
import { backupHelper } from "./backup.helper";

const backup: Backup = {
  app: "MiBridge", version: 1, createdAt: 1000,
  watches: [{ address: "AA:BB:CC:00:12:34", name: "Teste" }],
  files: [], days: [], nights: [], spo2: [{ watch: "AA:BB:CC:00:12:34", recordedAt: 1, value: 97 }], workouts: [], faces: [],
  alarms: { rules: [{ id: "a", metric: "spo2", op: "below", threshold: 92, intervalMinutes: 30, enabled: true }], history: [] },
};
const changed = (patch: object) => JSON.stringify({ ...backup, ...patch });

describe("arquivo de backup", () => {
  it("lê o que escreveu", () => {
    expect(backupHelper.parse(JSON.stringify(backup))).toEqual(backup);
  });

  it("recusa o que não é um backup, ou é de uma versão mais nova", () => {
    expect(() => backupHelper.parse("não é json")).toThrow("não é um backup do MiBridge");
    expect(() => backupHelper.parse('{"a":1}')).toThrow("não é um backup do MiBridge");
    expect(() => backupHelper.parse(changed({ version: 2 }))).toThrow("versão mais nova");
  });

  it("recusa um backup estragado antes de gravar qualquer coisa", () => {
    for (const patch of [
      { spo2: [{ watch: "AA:BB:CC:00:12:34", recordedAt: "ontem", value: 97 }] },
      { spo2: [{ watch: "outro", recordedAt: 1, value: 97 }] },
      { days: undefined },
      { faces: [{ id: "1", name: "x", createdAt: 1, bin: "***", preview: "" }] },
      { alarms: { rules: [{ id: "a", metric: "nada" }], history: [] } },
    ])
      expect(() => backupHelper.parse(changed(patch))).toThrow("estragado");
  });

  it("binário vai e volta em base64", () => {
    expect(Array.from(backupHelper.fromBase64(backupHelper.toBase64(Uint8Array.from([0, 1, 255]))))).toEqual([0, 1, 255]);
  });

  it("o nome do arquivo leva data e hora do Mac, para um não passar por cima do outro", () => {
    expect(backupHelper.stamp(new Date(2026, 11, 3, 9, 5, 7))).toBe("2026-12-03-090507");
  });
});
