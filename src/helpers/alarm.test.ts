import { describe, expect, it } from "vitest";
import { alarmDetail, parseLimits, METRICS, metricLabel, metricUnit } from "./alarm";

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
    expect(metricLabel("heartRate")).toBe("Batimentos");
    expect(metricLabel("spo2")).toBe("Oxigenação (SpO2)");
    expect(metricUnit("heartRate")).toBe("bpm");
    expect(metricUnit("sleep")).toBe("min");
    expect(metricUnit("stress")).toBe("");
  });
});

describe("parseLimits", () => {
  it("converte o texto digitado em números", () => {
    expect(parseLimits("100", "10")).toEqual({ threshold: 100, intervalMinutes: 10 });
    expect(parseLimits("010", "05")).toEqual({ threshold: 10, intervalMinutes: 5 });
  });

  it("recusa campo vazio, intervalo menor que 1 ou quebrado", () => {
    expect(parseLimits("", "10")).toBeNull();
    expect(parseLimits("100", "")).toBeNull();
    expect(parseLimits("100", "0")).toBeNull();
    expect(parseLimits("100", "1.5")).toBeNull();
  });
});

describe("alarmDetail", () => {
  it("tira o nome da métrica do começo da mensagem", () => {
    expect(alarmDetail("Batimentos: 112 bpm (acima de 100 bpm)")).toBe("112 bpm (acima de 100 bpm)");
    expect(alarmDetail("sem prefixo")).toBe("sem prefixo");
  });
});
