import { formatHelper } from "../../helpers/format/format.helper";
import { workoutHelper } from "../../helpers/workout/workout.helper";
import { useSelectedItem } from "../../hooks/ui/useSelectedItem";
import { workoutTypeHelper } from "../../helpers/workout/workoutTypes.helper";
import { useWatchStore } from "../../stores/watch/watchStore";
import type { Workout } from "../../types/watch";
import { Columns } from "../charts/Columns";
import { Facts } from "../charts/Facts";
import { Sparkline } from "../charts/Sparkline";

function note(w: Workout): string | undefined {
  if (!w.summary) return "O resumo deste treino (esporte e calorias) ainda não chegou do relógio.";
  if (workoutTypeHelper.workoutTypeName(w.summary.sportCode) === undefined) return `O relógio gravou o esporte de código ${w.summary.sportCode}, que o app ainda não conhece.`;
  return undefined;
}

export function WorkoutDetail() {
  const workouts = useWatchStore((s) => s.workouts);
  const { item: workout, select } = useSelectedItem(workouts, (w) => w.start);
  if (!workout) return <p className="muted">Nenhum treino registrado ainda.</p>;
  const stats = workoutHelper.heartStats(workout);
  const bpm = (value: number | undefined) => (value === undefined ? null : `${value} bpm`);

  return (
    <>
      <Columns
        selected={workout.start}
        onSelect={select}
        items={[...workouts].reverse().map((w) => ({
          key: w.start,
          label: formatHelper.moment(w.start).slice(0, 5),
          value: workoutHelper.workoutSeconds(w),
          text: workoutHelper.workoutDuration(w),
        }))}
      />
      <p className="headline">
        <strong>{workoutHelper.workoutDuration(workout)}</strong>
        <span className="muted">
          {workoutHelper.workoutTitle(workout)} · {formatHelper.moment(workout.start)}
        </span>
      </p>
      {/* `.live` é o estilo do gráfico do detalhe; a caixa tem altura fixa para o diálogo não mudar de tamanho entre treinos */}
      <div className="live workout-chart">
        <p className="label">
          Batimentos durante o treino{stats ? ` · de ${stats.min} a ${stats.max} bpm` : ""}
        </p>
        {workoutHelper.readings(workout).length > 1 ? (
          <Sparkline
            values={workoutHelper.readings(workout)}
            height={60}
            label="Batimentos durante o treino"
            format={(bpm, i) => `${bpm} bpm · ${workoutHelper.elapsed(workoutHelper.readingSeconds(workout)[i])}`}
          />
        ) : (
          <p className="muted">O relógio não mediu batimentos suficientes neste treino para desenhar a linha.</p>
        )}
      </div>
      <Facts
        items={[
          ["Início", formatHelper.clock(workout.start)],
          ["Fim", formatHelper.clock(workout.end)],
          ["Batimentos (média)", bpm(stats?.avg)],
          ["Mínimo", bpm(stats?.min)],
          ["Máximo", bpm(stats?.max)],
          ["Calorias", workout.summary ? `${workout.summary.calories} kcal` : null],
          ["Calorias totais", workout.summary ? `${workout.summary.caloriesTotal} kcal` : null],
          ["Leituras", `${workoutHelper.readings(workout).length} de ${workout.heart.length} s`],
        ]}
      />
      {/* o espaço do aviso fica reservado, com ou sem aviso, pelo mesmo motivo */}
      <p className="pending note">{note(workout) ?? "\u00a0"}</p>
    </>
  );
}
