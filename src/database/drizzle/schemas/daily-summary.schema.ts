import { integer, primaryKey, sqliteTable } from "drizzle-orm/sqlite-core";
import { watchId } from "./watch.schema";

export const dailySummaries = sqliteTable(
  "daily_summaries",
  {
    watch_id: watchId(),
    recorded_at: integer("recorded_at").notNull(),
    steps: integer("steps"),
    active_calories: integer("active_calories"),
    calories: integer("calories"),
    standing_hours: integer("standing_hours"),
    heart_resting: integer("heart_resting"),
    heart_min: integer("heart_min"),
    heart_max: integer("heart_max"),
    heart_avg: integer("heart_avg"),
    stress_avg: integer("stress_avg"),
    spo2_avg: integer("spo2_avg"),
  },
  (t) => [primaryKey({ columns: [t.watch_id, t.recorded_at] })],
);
