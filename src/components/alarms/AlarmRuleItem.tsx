import { metricLabel, metricUnit, OP_LABEL } from "../../helpers/alarm";
import type { AlarmRule } from "../../types/alarm";
import { Icon } from "../ui/Icon";
import { IconTile } from "../ui/IconTile";
import { METRIC_ICON } from "./metricIcon";

/** Uma regra cadastrada, com os botões de editar e apagar. */
export function AlarmRuleItem({ rule, onEdit, onRemove }: { rule: AlarmRule; onEdit: () => void; onRemove: () => void }) {
  const unit = metricUnit(rule.metric);

  return (
    <li className="alarm-rule">
      <IconTile icon={METRIC_ICON[rule.metric]} size={18} />
      <div className="text">
        <strong>
          {metricLabel(rule.metric)}
          {/* regras desativadas em versões anteriores; salvar a edição reativa */}
          {!rule.enabled && <small> · desativado, edite e salve para reativar</small>}
        </strong>
        <div className="chips">
          <span>
            <Icon name={rule.op === "above" ? "arrowUp" : "arrowDown"} size={12} />
            {OP_LABEL[rule.op]} de {rule.threshold}
            {unit === "%" ? "%" : ` ${unit}`}
          </span>
          <span>
            <Icon name="clock" size={12} />a cada {rule.intervalMinutes} min
          </span>
        </div>
      </div>
      <button className="icon-btn" title="Alterar métrica, condição, limiar ou intervalo" onClick={onEdit} aria-label={`Editar alarme de ${metricLabel(rule.metric)}`}>
        <Icon name="edit" size={14} /> Editar
      </button>
      <button className="icon-btn danger" title="Apagar este alarme (pede confirmação)" aria-label={`Apagar alarme de ${metricLabel(rule.metric)}`} onClick={onRemove}>
        <Icon name="trash" size={14} />
      </button>
    </li>
  );
}
