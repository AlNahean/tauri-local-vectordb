import { sqliteTable, text, integer } from "drizzle-orm/sqlite-core";
import { documentsTable } from "./documents";

export const embeddingsMetadataTable = sqliteTable("embeddings_metadata", {
  id: text("id").notNull().unique().primaryKey(),
  embedding_rowid: integer("embedding_rowid").notNull(), // References rowid from embeddings virtual table
  document_id: text("document_id")
    .notNull()
    .references(() => documentsTable.id, { onDelete: "cascade" }),
  chunk_text: text("chunk_text").notNull(), // Original text chunk
  chunk_index: integer("chunk_index").notNull(), // Order within document
});
