import { create } from "zustand";
import { dayDate } from "../helpers/format";
import type { WatchEvent } from "../types/events";
import type { Battery, CommandRow, Day, Device, DeviceInfo, LogLine, Night, Spo2Reading, Stats, Status } from "../types/watch";

export type WatchData = {
  status: Status;
  error: string | null;
  scanning: boolean;
  devices: Device[];
  battery: Battery | null;
  info: DeviceInfo | null;
  stats: Stats | null;
  /** Live heart rate readings, oldest first. */
  heartHistory: number[];
  /** When the watch last delivered data, in milliseconds. */
  lastSync: number | null;
  days: Day[];
  nights: Night[];
  /** Spot SpO2 measurements, newest first. */
  spo2: Spo2Reading[];
  rows: CommandRow[];
  log: LogLine[];
  /** The update asked with "Atualizar agora". */
  update: UpdateState;
};

export type UpdateState = "idle" | "running" | "done" | "failed";

export const initialWatchData: WatchData = {
  status: "disconnected",
  error: null,
  scanning: false,
  devices: [],
  battery: null,
  info: null,
  stats: null,
  heartHistory: [],
  lastSync: null,
  days: [],
  nights: [],
  spo2: [],
  rows: [],
  log: [],
  update: "idle",
};

/** Everything that was read from a watch. */
const NO_READINGS = {
  error: null,
  battery: null,
  info: null,
  stats: null,
  heartHistory: [],
  lastSync: null,
  days: [],
  nights: [],
  spo2: [],
  rows: [],
  log: [],
  update: "idle",
} satisfies Partial<WatchData>;

type WatchStore = WatchData & {
  apply: (event: WatchEvent) => void;
  startScan: () => void;
  startUpdate: () => void;
  /** Gives up waiting, or clears the result from the screen. */
  endUpdate: (result: "failed" | "idle") => void;
  fail: (error: string) => void;
  /** Drops every reading, after the watch is removed. */
  forget: () => void;
};

const MAX_ENTRIES = 2000;
const append = <T>(list: T[], item: T) => [...list.slice(-(MAX_ENTRIES - 1)), item];

/** History also arrives from disk while disconnected; that is not a sync. */
const synced = (state: WatchData) => (state.status === "authenticated" ? { lastSync: Date.now() } : {});

/** The new data after an event from the Rust side. */
function reduce(state: WatchData, event: WatchEvent): Partial<WatchData> {
  switch (event.kind) {
    case "found": {
      const old = state.devices.find((d) => d.address === event.address);
      const device = { address: event.address, name: event.name || old?.name || "" };
      return { devices: [...state.devices.filter((d) => d.address !== event.address), device] };
    }
    case "scanDone":
      return { scanning: false, error: event.error ?? state.error };
    case "status":
      return {
        ...(event.state === "authenticated" ? { lastSync: Date.now() } : {}),
        status: event.state,
        error: event.error,
        scanning: event.state === "connecting" ? false : state.scanning,
        ...(state.update === "running" && (event.error || event.state === "disconnected") ? { update: "failed" as const } : {}),
        // readings from a previous connection would look current
        ...(event.state === "connecting" ? { battery: null, info: null, stats: null, heartHistory: [], lastSync: null } : {}),
      };
    case "log":
      return { log: append(state.log, event) };
    case "command":
      return { rows: append(state.rows, event) };
    case "battery":
      return { battery: { level: event.level, charging: event.charging ?? state.battery?.charging ?? null } };
    case "device":
      return { info: event };
    case "stats":
      return {
        stats: event,
        heartHistory: event.heartRate ? [...state.heartHistory.slice(-59), event.heartRate] : state.heartHistory,
      };
    case "day":
      // newest first, one row per date (today's file changes its timestamp during the day)
      return {
        ...synced(state),
        days: [...state.days.filter((d) => dayDate(d) !== dayDate(event) || d.timestamp > event.timestamp), event]
          .sort((a, b) => b.timestamp - a.timestamp)
          .filter((d, i, all) => all.findIndex((o) => dayDate(o) === dayDate(d)) === i),
      };
    case "sleep": {
      // newest first; the same night arrives in several files, partial ones included
      const known = state.nights.find((n) => n.start === event.start);
      if (known && known.total >= event.total) return {};
      const nights = [...state.nights.filter((n) => n.start !== event.start), event];
      return { ...synced(state), nights: nights.sort((a, b) => b.start - a.start) };
    }
    case "spo2": {
      // the same measurement is read again from disk on every start
      if (state.spo2.some((r) => r.timestamp === event.timestamp)) return {};
      const spo2 = [...state.spo2, event].sort((a, b) => b.timestamp - a.timestamp);
      return { ...synced(state), spo2: spo2.slice(0, MAX_ENTRIES) };
    }
    case "updated":
      return state.update === "running" ? { update: "done" } : {};
    case "pruned":
      return {
        days: state.days.filter((d) => d.timestamp >= event.before),
        nights: state.nights.filter((n) => n.start >= event.before),
        spo2: state.spo2.filter((r) => r.timestamp >= event.before),
        rows: [],
        log: [],
      };
    case "alarm":
      // alarmes têm store próprio (useAlarmStore)
      return {};
  }
}

export const useWatchStore = create<WatchStore>()((set) => ({
  ...initialWatchData,
  apply: (event) => set((state) => reduce(state, event)),
  startScan: () => set({ scanning: true, error: null }),
  startUpdate: () => set({ update: "running" }),
  endUpdate: (update) => set({ update }),
  fail: (error) => set({ error }),
  forget: () => set(NO_READINGS),
}));
