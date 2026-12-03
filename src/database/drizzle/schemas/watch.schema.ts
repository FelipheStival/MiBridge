import { integer, sqliteTable, text } from "drizzle-orm/sqlite-core";

export const watches = sqliteTable("watches", {
  id: integer("id").primaryKey(),
  address: text("address").notNull().unique(),
  name: text("name").notNull(),
});

export const watchId = () =>
  integer("watch_id")
    .notNull()
    .references(() => watches.id, { onDelete: "cascade" });
