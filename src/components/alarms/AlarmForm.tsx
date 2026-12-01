import { useState } from "react";
import { METRICS, metricUnit, parseLimits } from "../../helpers/alarm";
import type { AlarmMetric, AlarmOp, AlarmRule } from "../../types/alarm";
import { Select } from "../ui/Select";
import { METRIC_ICON } from "./metricIcon";
import { NumberField } from "./NumberField";

const OP_OPTIONS: { value: AlarmOp; label: string }[] = [
  { value: "above", label: "acima de" },
  { value: "below", label: "abaixo de" },
];

type Props = {
  /** A regra em edição; `null` cria uma nova. */
  rule: AlarmRule | null;
  onSave: (rule: AlarmRule) => void;
  onCancel: () => void;
};

export function AlarmForm({ rule, onSave, onCancel }: Props) {
  const [metric, setMetric] = useState<AlarmMetric>(rule?.metric ?? "heartRate");
  const [op, setOp] = useState<AlarmOp>(rule?.op ?? "above");
  const [threshold, setThreshold] = useState(String(rule?.threshold ?? 100));
  const [every, setEvery] = useState(String(rule?.intervalMinutes ?? 10));
  const limits = parseLimits(threshold, every);

  const save = () => {
    if (limits) onSave({ id: rule?.id ?? crypto.randomUUID(), metric, op, ...limits, enabled: true });
  };

  return (
    <div className="alarm-config">
      <form
        className="alarm-form"
        onSubmit={(e) => {
          e.preventDefault();
          save();
        }}
      >
        <label className="field">
          <span>Métrica</span>
          <Select value={metric} options={METRICS.map((m) => ({ value: m.id, label: m.label }))} onChange={setMetric} icon={METRIC_ICON[metric]} />
        </label>
        <label className="field">
          <span>Condição</span>
          <Select value={op} options={OP_OPTIONS} onChange={setOp} icon={op === "above" ? "arrowUp" : "arrowDown"} />
        </label>
        <NumberField label="Limiar" icon="target" unit={metricUnit(metric)} step="any" value={threshold} onChange={setThreshold} />
        <NumberField label="Intervalo" icon="clock" unit="min" min={1} step={1} value={every} onChange={setEvery} />
      </form>
      <div className="alarm-config-actions">
        <button type="button" title="Voltar à lista sem salvar" onClick={onCancel}>
          Cancelar
        </button>
        <button
          type="button"
          className="primary"
          onClick={save}
          disabled={!limits}
          title={limits ? "Salvar e ativar este alarme" : "Preencha o limiar e um intervalo inteiro de pelo menos 1 minuto"}
        >
          {rule ? "Salvar alterações" : "Salvar alarme"}
        </button>
      </div>
    </div>
  );
}
