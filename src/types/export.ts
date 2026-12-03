import type { Day, Night, PendingNight, WorkoutSummary } from "./watch";

export type ActivityData =
  | ({ kind: "day" } & Omit<Day, "timestamp">)
  | { kind: "sleep"; nights: Night[]; pending: PendingNight | null }
  | { kind: "spo2"; readings: [timestamp: number, value: number][] }
  | { kind: "workout"; start: number; end: number; sport: number; heart: number[] }
  | ({ kind: "workoutSummary" } & Omit<WorkoutSummary, "sport"> & { sport: number; sportCode: number })
  | { kind: "unknown" };

export type ActivityFile = {
  fileId: number[];
  recordedAt: number;
  receivedAt: number;
  content: number[];
  ready: boolean;
  data: ActivityData;
};

export type FaceFile = { id: string; name: string; createdAt: number; bin: number[]; preview: number[] };
export type Known = {
  files: { fileId: number[]; receivedAt: number; night: number[] | null }[];
  hasSpo2: boolean;
  day: [number, number] | null;
  night: [number, number] | null;
};
