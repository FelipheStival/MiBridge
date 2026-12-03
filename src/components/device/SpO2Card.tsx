import { formatHelper } from "../../helpers/format/format.helper";
import { useWatchStore } from "../../stores/watch/watchStore";
import { Meter } from "../charts/Meter";
import { MetricCard } from "./MetricCard";

export function SpO2Card({ onOpen }: { onOpen: () => void }) {
  const day = useWatchStore((s) => s.days[0]);
  const latest = useWatchStore((s) => s.spo2[0]);
  // the last measurement taken on the watch; the daily average is often not computed
  const value = latest?.value ?? day?.spo2Avg;

  return (
    <MetricCard
      onOpen={onOpen}
      icon="air"
      title="Oxigenação (SpO2)"
      subtitle={latest ? `Medido em ${formatHelper.moment(latest.timestamp)}` : day ? `Média de ${formatHelper.dayDate(day)}` : "Sem dados"}
      tag={day?.stressAvg != null ? `Estresse ${day.stressAvg}` : undefined}
      value={value != null ? `${value}%` : null}
      unit="sat"
    >
      {value != null ? (
        <Meter percent={value} />
      ) : (
        <small>Meça o SpO2 no relógio e sincronize para ver aqui.</small>
      )}
    </MetricCard>
  );
}
