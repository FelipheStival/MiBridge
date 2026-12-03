import { describe, expect, it } from "vitest";
import type { AlarmRule } from "../../types/alarm";
import type { WatchEvent } from "../../types/events";
import { alarmHelper, METRICS } from "./alarm.helper";

describe("alarm metrics", () => {
  it("lists the seven metrics in order", () => {
    expect(METRICS.map((m) => m.id)).toEqual([
      "heartRate",
      "spo2",
      "stress",
      "steps",
      "calories",
      "sleep",
      "battery",
    ]);
  });

  it("labels and units match each metric", () => {
    expect(alarmHelper.metricLabel("heartRate")).toBe("Batimentos");
    expect(alarmHelper.metricLabel("spo2")).toBe("Oxigenação (SpO2)");
    expect(alarmHelper.metricUnit("heartRate")).toBe("bpm");
    expect(alarmHelper.metricUnit("sleep")).toBe("min");
    expect(alarmHelper.metricUnit("stress")).toBe("");
  });
});

describe("parseLimits", () => {
  it("converte o texto digitado em números", () => {
    expect(alarmHelper.parseLimits("100", "10")).toEqual({ threshold: 100, intervalMinutes: 10 });
    expect(alarmHelper.parseLimits("010", "05")).toEqual({ threshold: 10, intervalMinutes: 5 });
  });

  it("recusa campo vazio, intervalo menor que 1 ou quebrado", () => {
    expect(alarmHelper.parseLimits("", "10")).toBeNull();
    expect(alarmHelper.parseLimits("100", "")).toBeNull();
    expect(alarmHelper.parseLimits("100", "0")).toBeNull();
    expect(alarmHelper.parseLimits("100", "1.5")).toBeNull();
  });
});

describe("alarmDetail", () => {
  it("tira o nome da métrica do começo da mensagem", () => {
    expect(alarmHelper.alarmDetail("Batimentos: 112 bpm (acima de 100 bpm)")).toBe("112 bpm (acima de 100 bpm)");
    expect(alarmHelper.alarmDetail("sem prefixo")).toBe("sem prefixo");
  });
});

const rule = (over: Partial<AlarmRule> = {}): AlarmRule => ({ id: "r1", metric: "heartRate", op: "above", threshold: 100, intervalMinutes: 10, enabled: true, ...over });
const stats = (heartRate: number | null): WatchEvent => ({ kind: "stats", steps: null, calories: null, heartRate, standingHours: null });
const day = (over: Partial<Extract<WatchEvent, { kind: "day" }>> = {}): WatchEvent => ({
  kind: "day", timestamp: 0, steps: null, activeCalories: null, calories: null, standingHours: null,
  heartResting: null, heartMin: null, heartMax: null, heartAvg: null, stressAvg: null, spo2Avg: null, ...over,
});

describe("metricValue", () => {
  it("lê a métrica de cada tipo de evento e ignora leituras vazias", () => {
    expect(alarmHelper.metricValue(stats(90), "heartRate")).toBe(90);
    expect(alarmHelper.metricValue(stats(0), "heartRate")).toBeNull();
    expect(alarmHelper.metricValue(stats(null), "heartRate")).toBeNull();
    expect(alarmHelper.metricValue(day({ heartAvg: 70 }), "heartRate")).toBe(70);
    expect(alarmHelper.metricValue(day({ steps: 0 }), "steps")).toBe(0);
    expect(alarmHelper.metricValue(day({ calories: 1900 }), "calories")).toBe(1900);
    expect(alarmHelper.metricValue(day({ spo2Avg: 96 }), "spo2")).toBe(96);
    expect(alarmHelper.metricValue(day({ stressAvg: 30 }), "stress")).toBe(30);
    expect(alarmHelper.metricValue({ kind: "spo2", timestamp: 1, value: 97 }, "spo2")).toBe(97);
    expect(alarmHelper.metricValue({ kind: "sleep", start: 0, end: 1, total: 400, awake: 0, light: 0, rem: 0, deep: 0, stages: [] }, "sleep")).toBe(400);
    expect(alarmHelper.metricValue({ kind: "battery", level: 15, charging: false }, "battery")).toBe(15);
    expect(alarmHelper.metricValue(stats(90), "steps")).toBeNull();
    expect(alarmHelper.metricValue({ kind: "log", time: "", text: "" }, "battery")).toBeNull();
  });
});

describe("shouldFire", () => {
  it("dispara acima ou abaixo do limite, uma vez por intervalo", () => {
    expect(alarmHelper.shouldFire(rule(), undefined, 1000, 101)).toBe(true);
    expect(alarmHelper.shouldFire(rule(), undefined, 1000, 100)).toBe(false);
    expect(alarmHelper.shouldFire(rule({ op: "below", threshold: 90 }), undefined, 1000, 89)).toBe(true);
    expect(alarmHelper.shouldFire(rule({ enabled: false }), undefined, 1000, 150)).toBe(false);
    expect(alarmHelper.cooldownElapsed(1000, 1599, 10)).toBe(false);
    expect(alarmHelper.cooldownElapsed(1000, 1600, 10)).toBe(true);
  });
});

describe("describeRule", () => {
  it("escreve o valor com a unidade", () => {
    expect(alarmHelper.describeRule(rule(), 112)).toBe("Batimentos: 112 bpm (acima de 100 bpm)");
    expect(alarmHelper.describeRule(rule({ metric: "spo2", op: "below", threshold: 92 }), 90)).toBe("Oxigenação: 90% (abaixo de 92%)");
    expect(alarmHelper.describeRule(rule({ metric: "stress", threshold: 80 }), 85)).toBe("Estresse: 85 (acima de 80)");
  });
});

describe("isStale", () => {
  it("medições avulsas com mais de um dia não disparam", () => {
    const now = 1_000_000;
    expect(alarmHelper.isStale({ kind: "spo2", timestamp: now - 25 * 3600, value: 90 }, now)).toBe(true);
    expect(alarmHelper.isStale({ kind: "spo2", timestamp: now - 3600, value: 90 }, now)).toBe(false);
    expect(alarmHelper.isStale(stats(90), now)).toBe(false);
  });
});

describe("evaluate", () => {
  it("devolve os disparos e respeita o intervalo de cada regra", () => {
    const last = new Map<string, number>();
    const rules = [rule(), rule({ id: "r2", threshold: 200 })];
    const first = alarmHelper.evaluate(rules, stats(120), 1000, last);
    expect(first.map((a) => [a.ruleId, a.metric, a.message, a.timestamp])).toEqual([["r1", "heartRate", "Batimentos: 120 bpm (acima de 100 bpm)", 1000]]);
    expect(first[0].id).toMatch(/^r1-/);
    // dentro do intervalo: nada; depois dele: dispara de novo
    expect(alarmHelper.evaluate(rules, stats(130), 1100, last)).toEqual([]);
    expect(alarmHelper.evaluate(rules, stats(130), 1600, last)).toHaveLength(1);
  });

  it("ignora o evento antigo e eventos sem a métrica", () => {
    const last = new Map<string, number>();
    const old: WatchEvent = { kind: "spo2", timestamp: 0, value: 80 };
    expect(alarmHelper.evaluate([rule({ metric: "spo2", op: "below", threshold: 90 })], old, 10 * 24 * 3600, last)).toEqual([]);
    expect(alarmHelper.evaluate([rule()], { kind: "battery", level: 5, charging: false }, 1000, last)).toEqual([]);
  });
});
