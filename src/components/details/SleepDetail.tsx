import { clock, dayDate, duration } from "../../helpers/format";
import { sleepShares } from "../../helpers/metrics";
import { useSelectedItem } from "../../hooks/useSelectedItem";
import { useWatchStore } from "../../stores/watchStore";
import { Columns } from "../charts/Columns";
import { Facts } from "../charts/Facts";
import { Hypnogram } from "../charts/Hypnogram";

export function SleepDetail() {
  const nights = useWatchStore((s) => s.nights);
  const { item: night, select } = useSelectedItem(nights, (n) => n.start);
  if (!night) return <p className="muted">Nenhuma noite registrada ainda.</p>;
  const shares = sleepShares(night);

  return (
    <>
      <Columns
        selected={night.start}
        onSelect={select}
        items={[...nights].reverse().map((n) => ({
          key: n.start,
          label: dayDate({ timestamp: n.end }).slice(0, 5),
          value: n.total,
          text: duration(n.total),
        }))}
      />
      <p className="headline">
        <strong>{duration(night.total)}</strong>
        <span className="muted">
          {dayDate({ timestamp: night.end })} · dormiu às {clock(night.start)} e acordou às {clock(night.end)}
        </span>
      </p>
      <Hypnogram night={night} />
      <Facts
        items={[
          ["Profundo", `${duration(night.deep)} · ${shares.deep}%`],
          ["Leve", `${duration(night.light)} · ${shares.light}%`],
          ["REM", `${duration(night.rem)} · ${shares.rem}%`],
          ["Acordado", `${duration(night.awake)} · ${shares.awake}%`],
          ["Tempo na cama", duration(night.total + night.awake)],
          ["Eficiência", `${shares.efficiency}%`],
        ]}
      />
    </>
  );
}
