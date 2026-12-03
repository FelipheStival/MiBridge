import { integer, primaryKey, sqliteTable, uniqueIndex } from "drizzle-orm/sqlite-core";
import { watchId } from "./watch.schema";

export const sleepNights = sqliteTable(
  "sleep_nights",
  {
    id: integer("id").primaryKey(),
    watch_id: watchId(),
    started_at: integer("started_at").notNull(),
    ended_at: integer("ended_at").notNull(),
    total_minutes: integer("total_minutes"),
    awake_minutes: integer("awake_minutes"),
    light_minutes: integer("light_minutes"),
    rem_minutes: integer("rem_minutes"),
    deep_minutes: integer("deep_minutes"),
  },
  (t) => [uniqueIndex("uq_sleep_nights_watch_start").on(t.watch_id, t.started_at)],
);

export const sleepStages = sqliteTable(
  "sleep_stages",
  {
    night_id: integer("night_id")
      .notNull()
      .references(() => sleepNights.id, { onDelete: "cascade" }),
    position: integer("position").notNull(),
    stage: integer("stage").notNull(),
    minutes: integer("minutes").notNull(),
  },
  (t) => [primaryKey({ columns: [t.night_id, t.position] })],
);
