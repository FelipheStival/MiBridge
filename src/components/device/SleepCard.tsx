import { formatHelper } from "../../helpers/format/format.helper";
import { metricsHelper } from "../../helpers/metrics/metrics.helper";
import { useWatchStore } from "../../stores/watch/watchStore";
import { SleepStages } from "../charts/SleepStages";
import { MetricCard } from "./MetricCard";

export function SleepCard({ onOpen }: { onOpen: () => void }) {
  const night = useWatchStore((s) => s.nights[0]);
  const pending = useWatchStore((s) => s.pendingNight);

  // the watch sent the newest night before working out its stages
  if (pending && !night) {
    return (
      <MetricCard
        onOpen={onOpen}
        icon="moon"
        title="Sono"
        subtitle={`Dormiu às ${formatHelper.clock(pending.start)} e acordou às ${formatHelper.clock(pending.end)}`}
        tag="Calculando"
        value={formatHelper.duration(metricsHelper.inBedMinutes(pending))}
        unit="na cama"
      >
        <p className="pending">O relógio ainda está calculando as fases do sono. Sincronize de novo mais tarde.</p>
      </MetricCard>
    );
  }

  return (
    <MetricCard
      onOpen={onOpen}
      icon="moon"
      title="Sono"
      subtitle={night ? `Acordou em ${formatHelper.dayDate({ timestamp: night.end })}` : "Sem dados"}
      tag={night ? `Eficiência ${metricsHelper.sleepShares(night).efficiency}%` : undefined}
      value={night ? formatHelper.duration(night.total) : null}
      unit="de sono"
    >
      {night && <SleepStages night={night} />}
      {night && pending && pending.start > night.start && (
        <p className="pending">
          A noite mais recente ({formatHelper.clock(pending.start)} às {formatHelper.clock(pending.end)}) ainda está sendo calculada pelo relógio.
        </p>
      )}
    </MetricCard>
  );
}
