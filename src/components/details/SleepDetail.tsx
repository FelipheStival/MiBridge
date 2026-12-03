import { formatHelper } from "../../helpers/format/format.helper";
import { metricsHelper } from "../../helpers/metrics/metrics.helper";
import { useSelectedItem } from "../../hooks/ui/useSelectedItem";
import { useWatchStore } from "../../stores/watch/watchStore";
import { Columns } from "../charts/Columns";
import { Facts } from "../charts/Facts";
import { Hypnogram } from "../charts/Hypnogram";

export function SleepDetail() {
  const nights = useWatchStore((s) => s.nights);
  const pending = useWatchStore((s) => s.pendingNight);
  const { item: night, select } = useSelectedItem(nights, (n) => n.start);
  // the newest night, sent by the watch before it worked out the stages
  const note = pending && (!night || pending.start > night.start) && (
    <p className="pending">
      A noite de {formatHelper.dayDate({ timestamp: pending.end })} (dormiu às {formatHelper.clock(pending.start)} e acordou às {formatHelper.clock(pending.end)},{" "}
      {formatHelper.duration(metricsHelper.inBedMinutes(pending))} na cama) ainda está sendo calculada pelo relógio. Sincronize de novo mais tarde.
    </p>
  );
  if (!night) return note || <p className="muted">Nenhuma noite registrada ainda.</p>;
  const shares = metricsHelper.sleepShares(night);

  return (
    <>
      {note}
      <Columns
        selected={night.start}
        onSelect={select}
        items={[...nights].reverse().map((n) => ({
          key: n.start,
          label: formatHelper.dayDate({ timestamp: n.end }).slice(0, 5),
          value: n.total,
          text: formatHelper.duration(n.total),
        }))}
      />
      <p className="headline">
        <strong>{formatHelper.duration(night.total)}</strong>
        <span className="muted">
          {formatHelper.dayDate({ timestamp: night.end })} · dormiu às {formatHelper.clock(night.start)} e acordou às {formatHelper.clock(night.end)}
        </span>
      </p>
      <Hypnogram night={night} />
      <Facts
        items={[
          ["Profundo", `${formatHelper.duration(night.deep)} · ${shares.deep}%`],
          ["Leve", `${formatHelper.duration(night.light)} · ${shares.light}%`],
          ["REM", `${formatHelper.duration(night.rem)} · ${shares.rem}%`],
          ["Acordado", `${formatHelper.duration(night.awake)} · ${shares.awake}%`],
          ["Tempo na cama", formatHelper.duration(night.total + night.awake)],
          ["Eficiência", `${shares.efficiency}%`],
        ]}
      />
    </>
  );
}
