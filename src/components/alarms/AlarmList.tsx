import type { AlarmRule } from "../../types/alarm";
import { EmptyState } from "../ui/EmptyState";
import { AlarmRuleItem } from "./AlarmRuleItem";

type Props = { rules: AlarmRule[]; onEdit: (rule: AlarmRule) => void; onRemove: (rule: AlarmRule) => void };

export function AlarmList({ rules, onEdit, onRemove }: Props) {
  return (
    <>
      {rules.length === 0 && (
        <EmptyState icon="alarm" title="Nenhum alarme ainda">
          Toque no + para criar seu primeiro alarme e ser avisado quando uma métrica passar do limite.
        </EmptyState>
      )}
      <ul className="alarm-rules">
        {rules.map((r) => (
          <AlarmRuleItem key={r.id} rule={r} onEdit={() => onEdit(r)} onRemove={() => onRemove(r)} />
        ))}
      </ul>
    </>
  );
}
