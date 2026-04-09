import { sql } from "drizzle-orm";

/**
 * Raw SQL for creating the embeddings virtual table using sqlite-vec
 * This is a manual table definition since Drizzle doesn't support
 * VIRTUAL TABLE with vec0 directly
 */
export const createEmbeddingsTableSQL = `
CREATE VIRTUAL TABLE embeddings USING vec0(
  embedding float[768]
);
`;
