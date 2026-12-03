import { integer, primaryKey, sqliteTable } from "drizzle-orm/sqlite-core";
import { watchId } from "./watch.schema";

export const spo2Readings = sqliteTable(
  "spo2_readings",
  {
    watch_id: watchId(),
    recorded_at: integer("recorded_at").notNull(),
    value: integer("value").notNull(),
  },
  (t) => [primaryKey({ columns: [t.watch_id, t.recorded_at] })],
);
