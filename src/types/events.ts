import type { AlarmEvent } from "./alarm";
import type { Battery, CommandRow, Day, Device, DeviceInfo, LogLine, Night, Spo2Reading, Stats, Status } from "./watch";

/** What the Rust side sends on the `relogio` event. */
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
  | ({ kind: "spo2" } & Spo2Reading)
  | ({ kind: "alarm" } & AlarmEvent)
  /** Old data was deleted: everything from before `before` (Unix seconds) and the log. */
  | { kind: "pruned"; before: number }
  /** A file arrived after "Atualizar agora". */
  | { kind: "updated" };
