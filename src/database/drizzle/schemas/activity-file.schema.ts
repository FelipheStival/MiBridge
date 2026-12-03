import { integer, primaryKey, sqliteTable } from "drizzle-orm/sqlite-core";
import { bytes } from "./bytes";
import { watchId } from "./watch.schema";

export const activityFiles = sqliteTable(
  "activity_files",
  {
    watch_id: watchId(),
    file_id: bytes("file_id").notNull(),
    recorded_at: integer("recorded_at").notNull(),
    content: bytes("content").notNull(),
    received_at: integer("received_at").notNull(),
  },
  (t) => [primaryKey({ columns: [t.watch_id, t.file_id] })],
);
