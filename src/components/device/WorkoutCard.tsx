import { formatHelper } from "../../helpers/format/format.helper";
import { workoutHelper } from "../../helpers/workout/workout.helper";
import { useWatchStore } from "../../stores/watch/watchStore";
import { Sparkline } from "../charts/Sparkline";
import { MetricCard } from "./MetricCard";

export function WorkoutCard({ onOpen }: { onOpen: () => void }) {
  const workout = useWatchStore((s) => s.workouts[0]);
  const stats = workout && workoutHelper.heartStats(workout);

  return (
    <MetricCard
      onOpen={onOpen}
      icon="flame"
      title="Treinos"
      subtitle={workout ? `${workoutHelper.workoutTitle(workout)} · ${formatHelper.moment(workout.start)}` : "Sem treinos"}
      tag={stats ? `${stats.avg} bpm em média` : undefined}
      value={workout ? workoutHelper.workoutDuration(workout) : null}
      unit="de treino"
      aside={[workout?.summary && `${workout.summary.calories} kcal`, stats && `${stats.min} a ${stats.max} bpm`].filter(Boolean).join(" · ") || undefined}
    >
      {workout && <Sparkline values={workoutHelper.readings(workout)} height={40} label="Batimentos durante o treino" format={(bpm) => `${bpm} bpm`} />}
    </MetricCard>
  );
}
