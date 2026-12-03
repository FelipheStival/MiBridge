import { integer, primaryKey, sqliteTable } from "drizzle-orm/sqlite-core";
import { bytes } from "./bytes";
import { watchId } from "./watch.schema";

export const workouts = sqliteTable(
  "workouts",
  {
    watch_id: watchId(),
    started_at: integer("started_at").notNull(),
    ended_at: integer("ended_at").notNull(),
    sport: integer("sport").notNull(),
    // daqui para baixo vem do arquivo de resumo
    sport_code: integer("sport_code"),
    active_seconds: integer("active_seconds"),
    calories: integer("calories"),
    calories_total: integer("calories_total"),
    heart_avg: integer("heart_avg"),
    heart_max: integer("heart_max"),
    heart_min: integer("heart_min"),
    heart_per_second: bytes("heart_per_second"),
  },
  (t) => [primaryKey({ columns: [t.watch_id, t.started_at, t.sport] })],
);
