use rusqlite::params;
use serde::{Deserialize, Serialize};
use crate::db::database::Database;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub name: String,
    pub path: String,
    pub doc_type: String, // "pdf" or "md"
    pub project_id: String,
    pub date_created: String,
    pub date_added: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartialDocument {
    pub id: String,
    pub name: String,
    pub path: String,
    pub doc_type: String,
    pub project_id: String,
}

/// Insert a new document into the database
pub fn insert_document(
    db: &Database,
    doc: &PartialDocument,
) -> Result<usize, rusqlite::Error> {
    let mut stmt = db.connection.prepare(
        "INSERT INTO documents (id, name, path, type, project_id, date_created, date_added)
         VALUES (?1, ?2, ?3, ?4, ?5, datetime('now'), datetime('now'))"
    )?;
    stmt.execute(params![
        doc.id,
        doc.name,
        doc.path,
        doc.doc_type,
        doc.project_id,
    ])
}

/// Get all documents
pub fn get_documents(db: &Database) -> Result<Vec<Document>, rusqlite::Error> {
    let mut stmt = db
        .connection
        .prepare("SELECT id, name, path, type, project_id, date_created, date_added FROM documents ORDER BY date_created DESC")?;

    let documents = stmt.query_map([], |row| {
        Ok(Document {
            id: row.get(0)?,
            name: row.get(1)?,
            path: row.get(2)?,
            doc_type: row.get(3)?,
            project_id: row.get(4)?,
            date_created: row.get(5)?,
            date_added: row.get(6)?,
        })
    })?;

    let mut result = Vec::new();
    for doc in documents {
        result.push(doc?);
    }
    Ok(result)
}

/// Get documents for a specific project
pub fn get_documents_by_project(
    db: &Database,
    project_id: &str,
) -> Result<Vec<Document>, rusqlite::Error> {
    let mut stmt = db.connection.prepare(
        "SELECT id, name, path, type, project_id, date_created, date_added FROM documents WHERE project_id = ?1 ORDER BY date_created DESC"
    )?;

    let documents = stmt.query_map(params![project_id], |row| {
        Ok(Document {
            id: row.get(0)?,
            name: row.get(1)?,
            path: row.get(2)?,
            doc_type: row.get(3)?,
            project_id: row.get(4)?,
            date_created: row.get(5)?,
            date_added: row.get(6)?,
        })
    })?;

    let mut result = Vec::new();
    for doc in documents {
        result.push(doc?);
    }
    Ok(result)
}

/// Get a single document by ID
pub fn get_document_by_id(db: &Database, document_id: &str) -> Result<Option<Document>, rusqlite::Error> {
    let mut stmt = db.connection.prepare(
        "SELECT id, name, path, type, project_id, date_created, date_added FROM documents WHERE id = ?1"
    )?;

    let result = stmt.query_row(params![document_id], |row| {
        Ok(Document {
            id: row.get(0)?,
            name: row.get(1)?,
            path: row.get(2)?,
            doc_type: row.get(3)?,
            project_id: row.get(4)?,
            date_created: row.get(5)?,
            date_added: row.get(6)?,
        })
    });

    match result {
        Ok(doc) => Ok(Some(doc)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Delete a document by ID
pub fn delete_document(db: &Database, document_id: &str) -> Result<usize, rusqlite::Error> {
    let mut stmt = db.connection.prepare("DELETE FROM documents WHERE id = ?1")?;
    stmt.execute(params![document_id])
}
