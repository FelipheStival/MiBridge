import { WorkoutCategory } from "../../enums/WorkoutCategory";
import type { Workout } from "../../types/watch";
import { formatHelper } from "../format/format.helper";
import { workoutTypeHelper } from "./workoutTypes.helper";

const CATEGORY_NAMES: Record<WorkoutCategory, string> = {
  [WorkoutCategory.OutdoorRunning]: "Corrida ao ar livre",
  [WorkoutCategory.WalkingV1]: "Caminhada",
  [WorkoutCategory.Treadmill]: "Esteira",
  [WorkoutCategory.OutdoorCyclingV2]: "Ciclismo",
  [WorkoutCategory.IndoorCycling]: "Ciclismo indoor",
  [WorkoutCategory.Freestyle]: "Treino livre",
  [WorkoutCategory.PoolSwimming]: "Natação em piscina",
  [WorkoutCategory.Elliptical]: "Elíptico",
  [WorkoutCategory.Rowing]: "Remo",
  [WorkoutCategory.JumpRoping]: "Pular corda",
  [WorkoutCategory.Hiit]: "HIIT",
  [WorkoutCategory.OutdoorWalkingV2]: "Caminhada",
  [WorkoutCategory.OutdoorCycling]: "Ciclismo",
};

export class WorkoutHelper {
  /**
   * O nome da categoria; "Treino" para uma que o app não conhece.
   */
  sportName(sport: number): string {
    return CATEGORY_NAMES[sport as WorkoutCategory] ?? "Treino";
  }

  /**
   * O nome do treino: o esporte que o relógio gravou, se o resumo chegou e o código é conhecido.
   */
  workoutTitle(workout: Workout) {
    return (workout.summary && workoutTypeHelper.workoutTypeName(workout.summary.sportCode)) || this.sportName(workout.sport);
  }

  /**
   * As leituras de batimentos do treino, sem os segundos em que o relógio não mediu.
   */
  readings(workout: Workout) {
    return workout.heart.filter((bpm) => bpm > 0);
  }

  /**
   * Média, mínimo e máximo dos batimentos; `null` se não há nenhum. Sem as leituras, vale o resumo.
   */
  heartStats(workout: Workout) {
    const values = this.readings(workout);
    if (values.length > 0) {
      return {
        avg: Math.round(values.reduce((sum, bpm) => sum + bpm, 0) / values.length),
        min: Math.min(...values),
        max: Math.max(...values),
      };
    }
    const summary = workout.summary;
    return summary && summary.heartAvg > 0 ? { avg: summary.heartAvg, min: summary.heartMin, max: summary.heartMax } : null;
  }

  /**
   * Segundos de treino: os do resumo, ou um por leitura de batimentos.
   */
  workoutSeconds(workout: Workout) {
    return workout.summary?.activeSeconds ?? workout.heart.length;
  }

  /**
   * "1:01" até uma hora; "1h05" depois.
   */
  workoutDuration(workout: Workout) {
    const seconds = this.workoutSeconds(workout);
    if (seconds >= 3600) return formatHelper.duration(Math.floor(seconds / 60));
    return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
  }

  /**
   * Em que segundo do treino cada leitura de `readings` foi feita.
   */
  readingSeconds(workout: Workout) {
    return workout.heart.flatMap((bpm, second) => (bpm > 0 ? [second] : []));
  }

  /**
   * "0:05", "1:01", "1:05:00": o tempo desde o começo do treino.
   */
  elapsed(seconds: number) {
    const pad = (n: number) => String(n).padStart(2, "0");
    const [h, m, s] = [Math.floor(seconds / 3600), Math.floor((seconds % 3600) / 60), seconds % 60];
    return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${m}:${pad(s)}`;
  }
}

export const workoutHelper = new WorkoutHelper();
