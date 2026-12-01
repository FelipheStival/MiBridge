export type Status = "disconnected" | "connecting" | "negotiating" | "authenticating" | "collecting" | "authenticated";
export type Device = { address: string; name: string };
export type SavedWatch = { address: string; name: string } | null;
export type Battery = { level: number; charging: boolean | null };
export type DeviceInfo = { model: string; firmware: string; serial: string };
export type LogLine = { time: string; text: string };
export type CommandRow = { time: string; sent: boolean; commandType: number; subtype: number | null; fields: string };

export type Stats = {
  steps: number | null;
  calories: number | null;
  heartRate: number | null;
  standingHours: number | null;
};

export type Day = {
  timestamp: number;
  steps: number | null;
  activeCalories: number | null;
  calories: number | null;
  standingHours: number | null;
  heartResting: number | null;
  heartMin: number | null;
  heartMax: number | null;
  heartAvg: number | null;
  stressAvg: number | null;
  spo2Avg: number | null;
};

/** A measurement taken on the watch, outside the daily summary. */
export type Spo2Reading = { timestamp: number; value: number };

export type Night = {
  start: number;
  end: number;
  total: number;
  awake: number;
  light: number;
  rem: number;
  deep: number;
  /** [stage, minutes] in order from `start`: 0 awake, 1 light, 2 deep, 3 REM. */
  stages: [number, number][];
};
