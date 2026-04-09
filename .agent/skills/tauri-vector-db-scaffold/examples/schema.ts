import { sqliteTable, text } from "drizzle-orm/sqlite-core";
import { sql } from "drizzle-orm";

// Helper for SQLite dates to enforce ISO8601 text format
export const dateTime = (key: string) =>
  text(key)
    .notNull()
    .default(sql`(DATETIME('now'))`);

export const projectsTable = sqliteTable("projects", {
  id: text("id").notNull().unique().primaryKey(),
  name: text("name").notNull(),
});

// Note: Foreign keys are supported here.
// The actual vector BLOBs will live in a virtual table (`embeddings`)
// created manually in Rust, tied together using `doc_id`.
export const documentsMetadataTable = sqliteTable("documents_metadata", {
  id: text("id").notNull().unique().primaryKey(),
  name: text("name").notNull(),
  path: text("path").notNull(),
  type: text("type").notNull(),
  project_id: text("project_id")
    .notNull()
    .references(() => projectsTable.id, { onDelete: "cascade" }),
  date_created: dateTime("date_created"),
  date_added: dateTime("date_added"),
});
