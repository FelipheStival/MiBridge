import type { InputHTMLAttributes } from "react";
import { Icon, type IconName } from "../ui/Icon";

type Props = Omit<InputHTMLAttributes<HTMLInputElement>, "type" | "onChange" | "value"> & {
  label: string;
  icon: IconName;
  unit: string;
  /** Texto e não número: um campo numérico controlado vira 0 ao ser apagado. */
  value: string;
  onChange: (value: string) => void;
};

/** Campo numérico com ícone à esquerda e unidade à direita. */
export function NumberField({ label, icon, unit, value, onChange, ...input }: Props) {
  return (
    <label className="field">
      <span>{label}</span>
      <div className="with-unit">
        <span className="leading">
          <Icon name={icon} size={15} />
        </span>
        <input type="number" {...input} value={value} onChange={(e) => onChange(e.target.value)} />
        <span className="unit">{unit}</span>
      </div>
    </label>
  );
}
