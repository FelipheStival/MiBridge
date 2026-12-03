import { describe, expect, it } from "vitest";
import { WorkoutType } from "../../enums/WorkoutType";
import { workoutTypeHelper } from "./workoutTypes.helper";

// um enum numérico do TypeScript também tem o caminho de volta (valor -> nome) entre as chaves
const members = Object.values(WorkoutType).filter((value): value is WorkoutType => typeof value === "number");

describe("workout types", () => {
  it("has the 160 sports of the Gadgetbridge table, each one with a name in Portuguese", () => {
    expect(members).toHaveLength(160);
    for (const type of members) expect(workoutTypeHelper.workoutTypeName(type), WorkoutType[type]).toBeTruthy();
  });

  it("names the sports by their code", () => {
    expect(workoutTypeHelper.workoutTypeName(WorkoutType.Chess)).toBe("Xadrez");
    expect(workoutTypeHelper.workoutTypeName(WorkoutType.Checkers)).toBe("Damas");
    expect(workoutTypeHelper.workoutTypeName(WorkoutType.FreeTraining)).toBe("Treino livre");
    expect([WorkoutType.Chess, WorkoutType.Checkers, WorkoutType.OutdoorRunning]).toEqual([900, 901, 1]);
  });

  it("has no name for a code the table does not have", () => {
    expect(workoutTypeHelper.workoutTypeName(55555)).toBeUndefined();
    expect(workoutTypeHelper.workoutTypeName(0)).toBeUndefined();
  });
});
