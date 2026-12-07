import { describe, expect, it } from "vitest";
import type { Backup } from "../../types/backup";
import { csvHelper } from "./csv.helper";

const at = (day: number, hour = 12, minute = 0) => new Date(2026, 11, day, hour, minute).getTime() / 1000;
const W = "AA:BB:CC:00:12:34";
const data: Backup = {
  app: "MiBridge", version: 1, createdAt: at(3),
  watches: [{ address: W, name: '=Meu; "relógio"' }],
  files: [], faces: [], alarms: { rules: [], history: [] },
  days: [1, 3].map((d) => ({ watch: W, recordedAt: at(d), steps: d * 100, activeCalories: null, calories: 5, standingHours: 2, heartResting: 60, heartMin: 50, heartMax: 120, heartAvg: 70, stressAvg: null, spo2Avg: 97 })),
  nights: [
    { watch: W, start: at(2, 23, 10), end: at(3, 6, 50), total: 437, awake: 20, light: 250, rem: 95, deep: 92, stages: [] },
    { watch: W, start: at(3, 22), end: at(3, 23), total: null, awake: null, light: null, rem: null, deep: null, stages: [] },
  ],
  spo2: [{ watch: W, recordedAt: at(3, 9, 5), value: 98 }],
  workouts: [{ watch: W, start: at(3, 7), end: at(3, 7, 31), sport: 8, heart: null, summary: null }],
};

const lines = (csv: string) => csv.replace(/^﻿/, "").trim().split("\r\n");

describe("planilhas CSV", () => {
  const sheets = Object.fromEntries(csvHelper.sheets(data, null).map((s) => [s.name, lines(s.content)]));

  it("uma planilha por assunto, do mais antigo para o mais novo, vazio onde não há leitura", () => {
    expect(Object.keys(sheets)).toEqual(["dias", "sono", "spo2", "treinos"]);
    expect(sheets.dias[1]).toBe(`2026-12-01;"'=Meu; ""relógio""";100;;5;2;60;50;120;70;;97`);
    expect(sheets.dias).toHaveLength(3);
  });

  it("noite ainda não calculada fica de fora", () => {
    expect(sheets.sono).toHaveLength(2);
    expect(sheets.sono[1]).toContain("2026-12-03;");
    expect(sheets.sono[1].endsWith(";23:10;06:50;437;20;250;95;92")).toBe(true);
  });

  it("começa com BOM, para a planilha ler os acentos", () => {
    expect(csvHelper.sheets(data, null)[0].content.startsWith("﻿data;relogio;")).toBe(true);
  });

  it("o período corta o que é mais antigo e não gera planilha vazia", () => {
    expect(lines(csvHelper.sheets(data, at(2))[0].content)).toHaveLength(2);
    expect(csvHelper.sheets(data, at(4))).toEqual([]);
  });
});
