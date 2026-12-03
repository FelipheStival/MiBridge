import type { Battery, CommandRow, Day, Device, DeviceInfo, LogLine, Night, PendingNight, Spo2Reading, Stats, Status, Upload, WatchFace, Workout, WorkoutSummary } from "./watch";

export type WatchEvent =
  | ({ kind: "found" } & Device)
  | { kind: "scanDone"; error: string | null }
  | { kind: "status"; state: Status; error: string | null }
  | ({ kind: "log" } & LogLine)
  | ({ kind: "command" } & CommandRow)
  | ({ kind: "battery" } & Battery)
  | ({ kind: "device" } & DeviceInfo)
  | ({ kind: "stats" } & Stats)
  | ({ kind: "day" } & Day)
  | ({ kind: "sleep" } & Night)
  | ({ kind: "sleepPending" } & PendingNight)
  | ({ kind: "workout" } & Workout)
  | ({ kind: "workoutSummary" } & WorkoutSummary)
  | ({ kind: "spo2" } & Spo2Reading)
  | ({ kind: "upload" } & Upload)
  | { kind: "faces"; faces: WatchFace[] }
  | { kind: "logsCleared" };

export type RelogioEvent = WatchEvent;
