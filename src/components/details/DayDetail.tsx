import type { ReactNode } from "react";
import { dayDate } from "../../helpers/format";
import { useSelectedItem } from "../../hooks/useSelectedItem";
import { useWatchStore } from "../../stores/watchStore";
import type { Day } from "../../types/watch";
import { Columns } from "../charts/Columns";
import { Facts } from "../charts/Facts";

type Props = {
  /** The value drawn as a bar for each day. */
  value: (day: Day) => number | null;
  unit: string;
  facts: (day: Day) => [string, ReactNode][];
  children?: ReactNode;
};

/** Day by day view shared by the metrics that come from the daily summary. */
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
          .map((d) => ({ key: d.timestamp, label: dayDate(d).slice(0, 5), value: value(d), text: text(d) }))}
      />
      <p className="headline">
        <strong>{text(day)}</strong>
        <span className="muted">{dayDate(day)}</span>
      </p>
      <Facts items={facts(day)} />
    </>
  );
}
