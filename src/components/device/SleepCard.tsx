import { dayDate, duration } from "../../helpers/format";
import { sleepShares } from "../../helpers/metrics";
import { useWatchStore } from "../../stores/watchStore";
import { SleepStages } from "../charts/SleepStages";
import { MetricCard } from "./MetricCard";

export function SleepCard({ onOpen }: { onOpen: () => void }) {
  const night = useWatchStore((s) => s.nights[0]);

  return (
    <MetricCard
      onOpen={onOpen}
      icon="moon"
      title="Sono"
      subtitle={night ? `Acordou em ${dayDate({ timestamp: night.end })}` : "Sem dados"}
      tag={night ? `Eficiência ${sleepShares(night).efficiency}%` : undefined}
      value={night ? duration(night.total) : null}
      unit="de sono"
    >
      {night && <SleepStages night={night} />}
    </MetricCard>
  );
}
