use rusqlite::{params, Result};
use serde::{Deserialize, Serialize};
use crate::db::database::Database;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingMetadata {
    pub id: String,
    pub embedding_rowid: i64,
    pub document_id: String,
    pub chunk_text: String,
    pub chunk_index: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub document_id: String,
    pub chunk_text: String,
    pub chunk_index: i32,
    pub distance: f64,
    pub embedding_id: String,
}

/// Insert an embedding and its metadata
pub fn insert_embedding(
    db: &Database,
    embedding_id: &str,
    embedding_vector: &[f32],
    document_id: &str,
    chunk_text: &str,
    chunk_index: i32,
) -> Result<usize> {
    // Convert embedding to byte format for sqlite-vec
    let embedding_bytes = embedding_vector
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect::<Vec<u8>>();

    // Insert into embeddings vector table
    let mut stmt = db.connection.prepare("INSERT INTO embeddings (embedding) VALUES (?1)")?;
    stmt.execute(params![&embedding_bytes])?;

    // Get the rowid of the inserted embedding
    let embedding_rowid: i64 = db
        .connection
        .query_row("SELECT last_insert_rowid()", [], |row| row.get(0))?;

    // Insert metadata
    let mut meta_stmt = db.connection.prepare(
        "INSERT INTO embeddings_metadata (id, embedding_rowid, document_id, chunk_text, chunk_index)
         VALUES (?1, ?2, ?3, ?4, ?5)"
    )?;
    meta_stmt.execute(params![
        embedding_id,
        embedding_rowid,
        document_id,
        chunk_text,
        chunk_index,
    ])
}

/// Search embeddings by vector similarity
pub fn search_embeddings(
    db: &Database,
    query_embedding: &[f32],
    limit: i32,
) -> Result<Vec<SearchResult>> {
    let embedding_bytes = query_embedding
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect::<Vec<u8>>();

    let mut stmt = db.connection.prepare(
        "SELECT e.rowid, distance FROM embeddings e WHERE embedding MATCH ?1
         ORDER BY distance
         LIMIT ?2"
    )?;

    let mut results = Vec::new();

    let rows = stmt.query_map(params![&embedding_bytes, limit], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, f64>(1)?))
    })?;

    for row_result in rows {
        let (rowid, distance) = row_result?;

        // Get metadata for this embedding
        let mut meta_stmt = db.connection.prepare(
            "SELECT id, document_id, chunk_text, chunk_index FROM embeddings_metadata WHERE embedding_rowid = ?1"
        )?;

        let metadata = meta_stmt.query_row(params![rowid], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i32>(3)?,
            ))
        })?;

        results.push(SearchResult {
            embedding_id: metadata.0,
            document_id: metadata.1,
            chunk_text: metadata.2,
            chunk_index: metadata.3,
            distance,
        });
    }

    Ok(results)
}

/// Get all embeddings for a document
pub fn get_embeddings_by_document(
    db: &Database,
    document_id: &str,
) -> Result<Vec<EmbeddingMetadata>> {
    let mut stmt = db.connection.prepare(
        "SELECT id, embedding_rowid, document_id, chunk_text, chunk_index FROM embeddings_metadata WHERE document_id = ?1 ORDER BY chunk_index"
    )?;

    let embeddings = stmt.query_map(params![document_id], |row| {
        Ok(EmbeddingMetadata {
            id: row.get(0)?,
            embedding_rowid: row.get(1)?,
            document_id: row.get(2)?,
            chunk_text: row.get(3)?,
            chunk_index: row.get(4)?,
        })
    })?;

    let mut result = Vec::new();
    for emb in embeddings {
        result.push(emb?);
    }
    Ok(result)
}

/// Count embeddings for a document
pub fn count_embeddings(db: &Database, document_id: &str) -> Result<i32> {
    let count: i32 = db.connection.query_row(
        "SELECT COUNT(*) FROM embeddings_metadata WHERE document_id = ?1",
        params![document_id],
        |row| row.get(0),
    )?;
    Ok(count)
}

/// Delete all embeddings for a document
pub fn delete_embeddings_by_document(db: &Database, document_id: &str) -> Result<usize> {
    let mut stmt = db
        .connection
        .prepare("DELETE FROM embeddings_metadata WHERE document_id = ?1")?;
    stmt.execute(params![document_id])
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentChunk {
    pub id: String,
    pub chunk_text: String,
    pub chunk_index: i32,
    pub vector: Vec<f32>,
}

/// Get all chunks and their vectors for a specific document
pub fn get_document_chunks(
    db: &Database,
    document_id: &str,
) -> Result<Vec<DocumentChunk>> {
    // Join metadata with the virtual vec0 table to get the raw vector blob
    let mut stmt = db.connection.prepare(
        "SELECT m.id, m.chunk_text, m.chunk_index, e.embedding
         FROM embeddings_metadata m
         JOIN embeddings e ON m.embedding_rowid = e.rowid
         WHERE m.document_id = ?1
         ORDER BY m.chunk_index"
    )?;

    let chunks = stmt.query_map(params![document_id], |row| {
        // Read the sqlite-vec blob
        let blob: Vec<u8> = row.get(3)?;
        
        // Convert little-endian bytes back to a vector of f32
        let vector: Vec<f32> = blob
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect();

        Ok(DocumentChunk {
            id: row.get(0)?,
            chunk_text: row.get(1)?,
            chunk_index: row.get(2)?,
            vector,
        })
    })?;

    let mut result = Vec::new();
    for chunk in chunks {
        result.push(chunk?);
    }
    
    Ok(result)
}