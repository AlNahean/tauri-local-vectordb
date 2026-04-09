import { sqliteTable, text } from "drizzle-orm/sqlite-core";
import { projectsTable } from "./projects";
import { dateTime } from "./helpers";

export const documentsTable = sqliteTable("documents", {
  id: text("id").notNull().unique().primaryKey(),
  name: text("name").notNull(),
  path: text("path").notNull(),
  type: text("type").notNull(), // "pdf" or "md"
  project_id: text("project_id")
    .notNull()
    .references(() => projectsTable.id, { onDelete: "cascade" }),
  date_created: dateTime("date_created"),
  date_added: dateTime("date_added"),
});
