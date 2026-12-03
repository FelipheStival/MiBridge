import { formatHelper } from "../../helpers/format/format.helper";
import { useWatchStore } from "../../stores/watch/watchStore";
import { Sparkline } from "../charts/Sparkline";
import { MetricCard } from "./MetricCard";

export function HeartCard({ onOpen }: { onOpen: () => void }) {
  const history = useWatchStore((s) => s.heartHistory);
  const day = useWatchStore((s) => s.days[0]);
  const live = history.at(-1);

  return (
    <MetricCard
      onOpen={onOpen}
      icon="heart"
      title="Frequência Cardíaca"
      subtitle={live ? "Ao vivo" : day ? `Média de ${formatHelper.dayDate(day)}` : "Sem leitura"}
      tag={day?.heartResting != null ? `Repouso ${day.heartResting} bpm` : undefined}
      value={live ?? day?.heartAvg}
      unit="bpm"
      aside={day?.heartMin != null ? `No dia: ${day.heartMin} a ${day.heartMax ?? "—"} bpm` : undefined}
    >
      {history.length > 1 ? (
        <Sparkline values={history} height={40} label="Últimas leituras ao vivo" format={(bpm) => `${bpm} bpm`} />
      ) : (
        <small>O gráfico aparece com as leituras ao vivo.</small>
      )}
    </MetricCard>
  );
}
