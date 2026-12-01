import { dayDate } from "../../helpers/format";
import { useWatchStore } from "../../stores/watchStore";
import { StepBars } from "../charts/StepBars";
import { MetricCard } from "./MetricCard";

export function StepsCard({ onOpen }: { onOpen: () => void }) {
  const days = useWatchStore((s) => s.days);
  const day = days[0];

  return (
    <MetricCard
      onOpen={onOpen}
      icon="steps"
      title="Passos e Atividade"
      subtitle={day ? dayDate(day) : "Sem dados"}
      tag={day?.standingHours != null ? `${day.standingHours} h em pé` : undefined}
      value={day?.steps?.toLocaleString("pt-BR")}
      unit="passos"
      aside={day?.activeCalories != null ? `${day.activeCalories} kcal ativas` : undefined}
    >
      <StepBars days={days} />
    </MetricCard>
  );
}
