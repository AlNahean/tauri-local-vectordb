use serde::{Deserialize, Serialize};
use rusqlite::named_params;
use tauri::State;
use std::sync::Mutex;
// Note: Assume DatabaseState is imported from your db.rs

#[derive(Serialize, Deserialize)]
pub struct PartialDocument {
    pub id: String,
    pub name: String,
    pub path: String,
    pub doc_type: String,
    pub project_id: String,
}

#[tauri::command]
pub fn store_document(
    state: State<'_, Mutex<DatabaseState>>, 
    doc: PartialDocument
) -> Result<usize, String> {
    println!("[COMMAND] Storing document in database...");

    // Lock the Mutex to safely access the connection
    let state = state.lock().unwrap();
    
    let mut statement = state.database.connection.prepare(
        "INSERT INTO documents_metadata (id, name, path, type, project_id) 
         VALUES (:id, :name, :path, :type, :project_id)"
    ).map_err(|e| e.to_string())?;

    let result = statement.execute(named_params!{
        ":id": doc.id,
        ":name": doc.name,
        ":path": doc.path,
        ":type": doc.doc_type,
        ":project_id": doc.project_id
    }).map_err(|e| e.to_string())?;

    Ok(result)
}
