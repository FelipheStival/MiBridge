import { integer, sqliteTable, text } from "drizzle-orm/sqlite-core";
import { bytes } from "./bytes";

export const watchFaces = sqliteTable("watch_faces", {
  id: text("id").primaryKey(),
  name: text("name").notNull(),
  created_at: integer("created_at").notNull(),
  bin: bytes("bin").notNull(),
  preview: bytes("preview").notNull(),
  design: text("design"),
});
