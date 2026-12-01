import type { AlarmMetric, AlarmOp } from "../types/alarm";

export const METRICS: { id: AlarmMetric; label: string; unit: string }[] = [
  { id: "heartRate", label: "Batimentos", unit: "bpm" },
  { id: "spo2", label: "Oxigenação (SpO2)", unit: "%" },
  { id: "stress", label: "Estresse", unit: "" },
  { id: "steps", label: "Passos", unit: "passos" },
  { id: "calories", label: "Calorias", unit: "kcal" },
  { id: "sleep", label: "Sono", unit: "min" },
  { id: "battery", label: "Bateria", unit: "%" },
];

export const OP_LABEL: Record<AlarmOp, string> = { above: "acima", below: "abaixo" };

export const metricLabel = (m: AlarmMetric) => METRICS.find((x) => x.id === m)!.label;
export const metricUnit = (m: AlarmMetric) => METRICS.find((x) => x.id === m)!.unit;

/** Converte o texto dos campos; `null` enquanto algum deles estiver inválido. */
export function parseLimits(threshold: string, interval: string) {
  const values = { threshold: Number(threshold), intervalMinutes: Number(interval) };
  const valid =
    threshold.trim() !== "" &&
    Number.isFinite(values.threshold) &&
    Number.isInteger(values.intervalMinutes) &&
    values.intervalMinutes >= 1;
  return valid ? values : null;
}

/** A mensagem do disparo sem o "Métrica: " do começo, que o card já mostra no título. */
export const alarmDetail = (message: string) => message.replace(/^[^:]+:\s*/, "");
