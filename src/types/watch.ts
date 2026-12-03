export type Status = "disconnected" | "connecting" | "negotiating" | "authenticating" | "collecting" | "authenticated";
export type Device = { address: string; name: string };
export type Upload = {
  state: "sending" | "installed" | "unconfirmed" | "failed";
  percent: number;
  id: string;
  name: string;
  message: string | null;
};
export type SavedFace = { id: string; name: string; createdAt: number; preview: string };
export type WatchFace = { id: string; name: string; active: boolean; canDelete: boolean };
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

export type Spo2Reading = { timestamp: number; value: number };

export type Night = {
  start: number;
  end: number;
  total: number;
  awake: number;
  light: number;
  rem: number;
  deep: number;
  stages: [number, number][];
};

export type PendingNight = { start: number; end: number };

export type WorkoutSummary = {
  start: number;
  end: number;
  sport: number;
  sportCode: number;
  activeSeconds: number;
  calories: number;
  caloriesTotal: number;
  heartAvg: number;
  heartMax: number;
  heartMin: number;
};

export type Workout = { start: number; end: number; sport: number; heart: number[]; summary?: WorkoutSummary };
