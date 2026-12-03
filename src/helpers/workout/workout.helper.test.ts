import { describe, expect, it } from "vitest";
import { WorkoutCategory } from "../../enums/WorkoutCategory";
import { WorkoutType } from "../../enums/WorkoutType";
import type { Workout } from "../../types/watch";
import { workoutHelper } from "./workout.helper";

const workout = (heart: number[]): Workout => ({ start: 1000, end: 1000 + heart.length, sport: 8, heart });

describe("workout helpers", () => {
  it("names the sport by the file subtype", () => {
    expect(workoutHelper.sportName(WorkoutCategory.Freestyle)).toBe("Treino livre");
    expect(workoutHelper.sportName(WorkoutCategory.OutdoorRunning)).toBe("Corrida ao ar livre");
    expect(workoutHelper.sportName(99)).toBe("Treino");
    // every category of the enum has a name of its own, not the generic one
    const categories = Object.values(WorkoutCategory).filter((value): value is WorkoutCategory => typeof value === "number");
    expect(categories).toHaveLength(13);
    for (const category of categories) expect(workoutHelper.sportName(category), WorkoutCategory[category]).not.toBe("Treino");
    expect([WorkoutCategory.Freestyle, WorkoutCategory.Hiit, WorkoutCategory.OutdoorCycling]).toEqual([8, 16, 23]);
  });

  it("ignores the seconds without a reading in the heart rate", () => {
    const w = workout([0, 0, 84, 83, 99, 0, 85]);
    expect(workoutHelper.readings(w)).toEqual([84, 83, 99, 85]);
    expect(workoutHelper.heartStats(w)).toEqual({ avg: 88, min: 83, max: 99 });
    expect(workoutHelper.heartStats(workout([0, 0]))).toBeNull();
  });

  it("writes the duration as minutes and seconds, then hours", () => {
    expect(workoutHelper.workoutDuration(workout(new Array(61).fill(80)))).toBe("1:01");
    expect(workoutHelper.workoutDuration(workout(new Array(5).fill(80)))).toBe("0:05");
    expect(workoutHelper.workoutDuration(workout(new Array(3900).fill(80)))).toBe("1h05");
  });
});

describe("workout with a summary", () => {
  const summary = { start: 1000, end: 1061, sport: 8, sportCode: WorkoutType.Checkers, activeSeconds: 61, calories: 3, caloriesTotal: 4, heartAvg: 89, heartMax: 99, heartMin: 80 };

  it("is named after the sport the watch recorded, or the category of the file without it", () => {
    expect(workoutHelper.workoutTitle({ ...workout([80]), summary })).toBe("Damas");
    expect(workoutHelper.workoutTitle({ ...workout([80]), summary: { ...summary, sportCode: WorkoutType.Chess } })).toBe("Xadrez");
    expect(workoutHelper.workoutTitle({ ...workout([80]), summary: { ...summary, sportCode: 55555 } })).toBe("Treino livre");
    expect(workoutHelper.workoutTitle(workout([80]))).toBe("Treino livre");
  });

  it("takes the duration from the summary and the heart rate from the readings, or from the summary without them", () => {
    expect(workoutHelper.workoutDuration({ ...workout(new Array(50).fill(80)), summary })).toBe("1:01");
    expect(workoutHelper.heartStats({ ...workout([]), summary })).toEqual({ avg: 89, min: 80, max: 99 });
    expect(workoutHelper.heartStats({ ...workout([]), summary: { ...summary, heartAvg: 0 } })).toBeNull();
  });
});

describe("reading times", () => {
  it("tells the second of each reading, skipping the seconds without one", () => {
    expect(workoutHelper.readingSeconds(workout([0, 0, 84, 83, 0, 99]))).toEqual([2, 3, 5]);
  });

  it("writes the time since the start", () => {
    expect([workoutHelper.elapsed(0), workoutHelper.elapsed(5), workoutHelper.elapsed(61), workoutHelper.elapsed(3905)]).toEqual(["0:00", "0:05", "1:01", "1:05:05"]);
  });
});
