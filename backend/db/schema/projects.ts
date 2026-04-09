import { sqliteTable, text, primaryKey } from "drizzle-orm/sqlite-core";
import { dateTime } from "./helpers";

export const projectsTable = sqliteTable("projects", {
  id: text("id").notNull().unique().primaryKey(),
  name: text("name").notNull(),
  color: text("color").notNull(),
  description: text("description"),
  date_created: dateTime("date_created"),
});
