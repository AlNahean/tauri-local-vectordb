import { sql } from "drizzle-orm";
import { text } from "drizzle-orm/sqlite-core";

/**
 * Helper to create a DateTime column with ISO8601 format
 * Automatically sets to current datetime when inserted
 */
export const dateTime = (key: string) =>
  text(key)
    .notNull()
    .default(sql`(DATETIME('now'))`);
