import type { ReactNode } from "react";
import { formatHelper } from "../../helpers/format/format.helper";
import { useSelectedItem } from "../../hooks/ui/useSelectedItem";
import { useWatchStore } from "../../stores/watch/watchStore";
import type { Day } from "../../types/watch";
import { Columns } from "../charts/Columns";
import { Facts } from "../charts/Facts";

type Props = {
  value: (day: Day) => number | null;
  unit: string;
  facts: (day: Day) => [string, ReactNode][];
  children?: ReactNode;
};

export function DayDetail({ value, unit, facts, children }: Props) {
  const days = useWatchStore((s) => s.days);
  const { item: day, select } = useSelectedItem(days, (d) => d.timestamp);
  if (!day) return <p className="muted">Nenhum dia registrado ainda.</p>;
  const text = (d: Day) => {
    const v = value(d);
    return v == null ? "sem leitura" : `${v.toLocaleString("pt-BR")} ${unit}`;
  };

  return (
    <>
      {children}
      <Columns
        selected={day.timestamp}
        onSelect={select}
        items={[...days]
          .reverse()
          .map((d) => ({ key: d.timestamp, label: formatHelper.dayDate(d).slice(0, 5), value: value(d), text: text(d) }))}
      />
      <p className="headline">
        <strong>{text(day)}</strong>
        <span className="muted">{formatHelper.dayDate(day)}</span>
      </p>
      <Facts items={facts(day)} />
    </>
  );
}
