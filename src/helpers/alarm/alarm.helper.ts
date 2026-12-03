import type { AlarmEvent, AlarmMetric, AlarmOp, AlarmRule } from "../../types/alarm";
import type { WatchEvent } from "../../types/events";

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

const SHORT_LABEL: Record<AlarmMetric, string> = {
  heartRate: "Batimentos",
  spo2: "Oxigenação",
  stress: "Estresse",
  steps: "Passos",
  calories: "Calorias",
  sleep: "Sono",
  battery: "Bateria",
};

const SAMPLE_MAX_AGE = 24 * 60 * 60;

export class AlarmHelper {
  /**
   * O nome da métrica.
   */
  metricLabel(m: AlarmMetric) {
    return METRICS.find((x) => x.id === m)!.label;
  }

  /**
   * A unidade da métrica.
   */
  metricUnit(m: AlarmMetric) {
    return METRICS.find((x) => x.id === m)!.unit;
  }

  /**
   * Converte o texto dos campos; `null` enquanto algum deles estiver inválido.
   */
  parseLimits(threshold: string, interval: string) {
    const values = { threshold: Number(threshold), intervalMinutes: Number(interval) };
    const valid =
      threshold.trim() !== "" &&
      Number.isFinite(values.threshold) &&
      Number.isInteger(values.intervalMinutes) &&
      values.intervalMinutes >= 1;
    return valid ? values : null;
  }

  /**
   * A mensagem do disparo sem o "Métrica: " do começo, que o card já mostra no título.
   */
  alarmDetail(message: string) {
    return message.replace(/^[^:]+:\s*/, "");
  }

  /**
   * O título do aviso de um alarme.
   */
  alarmTitle(metric: AlarmMetric) {
    return `Alarme: ${SHORT_LABEL[metric]}`;
  }

  /**
   * O valor numérico da métrica presente no evento, ignorando leituras nulas ou zero.
   */
  metricValue(event: WatchEvent, metric: AlarmMetric): number | null {
    switch (event.kind) {
      case "stats":
        return metric === "heartRate" && event.heartRate ? event.heartRate : null;
      case "day":
        switch (metric) {
          case "heartRate": return event.heartAvg ? event.heartAvg : null;
          case "steps": return event.steps;
          case "calories": return event.calories;
          case "spo2": return event.spo2Avg;
          case "stress": return event.stressAvg;
          default: return null;
        }
      case "spo2":
        return metric === "spo2" ? event.value : null;
      case "sleep":
        return metric === "sleep" ? event.total : null;
      case "battery":
        return metric === "battery" ? event.level : null;
      default:
        return null;
    }
  }

  /**
   * Se a leitura é uma medição avulsa antiga demais para disparar alarme.
   */
  isStale(event: WatchEvent, now: number) {
    return event.kind === "spo2" && Math.max(now - event.timestamp, 0) > SAMPLE_MAX_AGE;
  }

  /**
   * Se o intervalo entre dois disparos já passou.
   */
  cooldownElapsed(lastFired: number | undefined, now: number, intervalMinutes: number) {
    return lastFired === undefined || Math.max(now - lastFired, 0) >= intervalMinutes * 60;
  }

  /**
   * Se a regra deve disparar com este valor.
   */
  shouldFire(rule: AlarmRule, lastFired: number | undefined, now: number, value: number) {
    return rule.enabled && (rule.op === "above" ? value > rule.threshold : value < rule.threshold) && this.cooldownElapsed(lastFired, now, rule.intervalMinutes);
  }

  /**
   * "112 bpm", "95%", "40": espaço antes de unidade de palavra, `%` colado.
   */
  private valueText(value: number, unit: string) {
    return unit === "" ? `${value}` : unit === "%" ? `${value}%` : `${value} ${unit}`;
  }

  /**
   * A mensagem de um disparo.
   */
  describeRule(rule: AlarmRule, value: number): string {
    const unit = this.metricUnit(rule.metric);
    return `${SHORT_LABEL[rule.metric]}: ${this.valueText(value, unit)} (${OP_LABEL[rule.op]} de ${this.valueText(rule.threshold, unit)})`;
  }

  /**
   * Avalia o evento contra as regras ativas e devolve os disparos. `lastFired` guarda quando
   * cada regra disparou pela última vez e é atualizado aqui. `now` e os horários, em segundos.
   */
  evaluate(rules: AlarmRule[], event: WatchEvent, now: number, lastFired: Map<string, number>): AlarmEvent[] {
    if (this.isStale(event, now)) return [];
    const fired: AlarmEvent[] = [];
    for (const rule of rules.filter((r) => r.enabled)) {
      const value = this.metricValue(event, rule.metric);
      if (value === null || !this.shouldFire(rule, lastFired.get(rule.id), now, value)) continue;
      lastFired.set(rule.id, now);
      fired.push({ id: `${rule.id}-${crypto.randomUUID()}`, ruleId: rule.id, metric: rule.metric, message: this.describeRule(rule, value), timestamp: now });
    }
    return fired;
  }
}

export const alarmHelper = new AlarmHelper();
