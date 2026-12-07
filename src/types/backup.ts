import type { AlarmEvent, AlarmRule } from "./alarm";
import type { Day } from "./watch";

// `watch` é o endereço do relógio; binários vão em base64
export type Backup = {
  app: "MiBridge";
  version: 1;
  createdAt: number;
  watches: { address: string; name: string }[];
  files: { watch: string; fileId: string; recordedAt: number; content: string; receivedAt: number }[];
  days: ({ watch: string; recordedAt: number } & Omit<Day, "timestamp">)[];
  // `total` nulo: a noite que o relógio ainda não calculou
  nights: {
    watch: string;
    start: number;
    end: number;
    total: number | null;
    awake: number | null;
    light: number | null;
    rem: number | null;
    deep: number | null;
    stages: [stage: number, minutes: number][];
  }[];
  spo2: { watch: string; recordedAt: number; value: number }[];
  workouts: {
    watch: string;
    start: number;
    end: number;
    sport: number;
    heart: string | null;
    summary: {
      sportCode: number;
      activeSeconds: number;
      calories: number;
      caloriesTotal: number;
      heartAvg: number;
      heartMax: number;
      heartMin: number;
    } | null;
  }[];
  faces: { id: string; name: string; createdAt: number; bin: string; preview: string }[];
  alarms: { rules: AlarmRule[]; history: AlarmEvent[] };
};

export type Restored = { days: number; nights: number; spo2: number; workouts: number; faces: number };
