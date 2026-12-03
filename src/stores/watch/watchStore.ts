import { create } from "zustand";
import type { WatchEvent } from "../../types/events";
import type { Battery, CommandRow, Day, Device, DeviceInfo, LogLine, Night, PendingNight, Spo2Reading, Stats, Status, Upload, WatchFace, Workout } from "../../types/watch";

export type WatchData = {
  status: Status;
  error: string | null;
  scanning: boolean;
  devices: Device[];
  battery: Battery | null;
  info: DeviceInfo | null;
  stats: Stats | null;
  heartHistory: number[];
  lastSync: number | null;
  days: Day[];
  nights: Night[];
  pendingNight: PendingNight | null;
  workouts: Workout[];
  spo2: Spo2Reading[];
  rows: CommandRow[];
  log: LogLine[];
  upload: Upload | null;
  faces: WatchFace[] | null;
};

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
  pendingNight: null,
  workouts: [],
  spo2: [],
  rows: [],
  log: [],
  upload: null,
  faces: null,
};

const NO_READINGS = {
  error: null,
  battery: null,
  info: null,
  stats: null,
  heartHistory: [],
  lastSync: null,
  days: [],
  nights: [],
  pendingNight: null,
  workouts: [],
  spo2: [],
  rows: [],
  log: [],
  upload: null,
  faces: null,
} satisfies Partial<WatchData>;

type WatchStore = WatchData & {
  apply: (event: WatchEvent) => void;
  startScan: () => void;
  fail: (error: string) => void;
  forget: () => void;
};

const MAX_ENTRIES = 2000;
const append = <T>(list: T[], item: T) => [...list.slice(-(MAX_ENTRIES - 1)), item];

const synced = (state: WatchData) =>
  state.status === "authenticated" || state.status === "collecting" ? { lastSync: Date.now() } : {};

const covers = (night: Night, pending: PendingNight) => night.start <= pending.end && night.end >= pending.start;

const putWorkout = (workouts: Workout[], workout: Workout) =>
  [...workouts.filter((w) => w.start !== workout.start), workout].sort((a, b) => b.start - a.start);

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
        // a connection that drops in the middle of an upload ends it
        ...(event.state !== "authenticated" && state.upload?.state === "sending"
          ? { upload: { ...state.upload, state: "failed" as const, message: "A conexão com o relógio caiu durante o envio." } }
          : {}),
        ...(event.state === "authenticated" ? { lastSync: Date.now() } : {}),
        status: event.state,
        error: event.error,
        scanning: event.state === "connecting" ? false : state.scanning,
        // readings from a previous connection would look current
        ...(event.state === "connecting" ? { battery: null, info: null, stats: null, heartHistory: [], lastSync: null, faces: null } : {}),
      };
    case "log":
      return { log: append(state.log, event) };
    case "faces":
      return { faces: event.faces };
    case "upload": {
      const { kind: _kind, ...upload } = event;
      // while sending, the percentage is all that comes: the name stays
      return { upload: upload.state === "sending" ? { ...state.upload, ...upload, id: state.upload?.id ?? "", name: state.upload?.name ?? "" } : upload };
    }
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
    case "day": {
      // newest first, one row per date (today's file changes its timestamp during the day)
      // `toDateString` é barato: o histórico inteiro passa por aqui ao abrir o app
      const date = (d: { timestamp: number }) => new Date(d.timestamp * 1000).toDateString();
      const same = date(event);
      const others = state.days.filter((d) => date(d) !== same || d.timestamp > event.timestamp);
      const newer = others.some((d) => date(d) === same);
      return { ...synced(state), days: newer ? others : [...others, event].sort((a, b) => b.timestamp - a.timestamp) };
    }
    case "sleep": {
      // newest first; the same night arrives in several files, partial ones included
      const known = state.nights.find((n) => n.start === event.start);
      if (known && known.total >= event.total) return {};
      const nights = [...state.nights.filter((n) => n.start !== event.start), event];
      return {
        ...synced(state),
        nights: nights.sort((a, b) => b.start - a.start),
        pendingNight: state.pendingNight && covers(event, state.pendingNight) ? null : state.pendingNight,
      };
    }
    case "workout": {
      // the same workout is read again from disk on every start
      const known = state.workouts.find((w) => w.start === event.start);
      if (known && known.heart.length >= event.heart.length) return {};
      const { kind: _kind, ...workout } = event;
      return { ...synced(state), workouts: putWorkout(state.workouts, { ...workout, summary: known?.summary }) };
    }
    case "workoutSummary": {
      // the summary and the details are two files of the same workout, in any order
      const { kind: _kind, ...summary } = event;
      const known = state.workouts.find((w) => w.start === event.start);
      const workout = known ?? { start: event.start, end: event.end, sport: event.sport, heart: [] };
      return { ...synced(state), workouts: putWorkout(state.workouts, { ...workout, summary }) };
    }
    case "sleepPending": {
      // a finished night that covers it is better, and only the newest pending one is of use
      if (state.nights.some((n) => covers(n, event))) return {};
      if (state.pendingNight && state.pendingNight.start >= event.start) return {};
      return { ...synced(state), pendingNight: { start: event.start, end: event.end } };
    }
    case "spo2": {
      // the same measurement is read again from disk on every start
      if (state.spo2.some((r) => r.timestamp === event.timestamp)) return {};
      const spo2 = [...state.spo2, event].sort((a, b) => b.timestamp - a.timestamp);
      return { ...synced(state), spo2: spo2.slice(0, MAX_ENTRIES) };
    }
    // os arquivos de log foram apagados: as linhas em memória vão junto
    case "logsCleared":
      return { rows: [], log: [] };
  }
}

export const useWatchStore = create<WatchStore>()((set) => ({
  ...initialWatchData,
  apply: (event) => set((state) => reduce(state, event)),
  startScan: () => set({ scanning: true, error: null }),
  fail: (error) => set({ error }),
  forget: () => set(NO_READINGS),
}));
