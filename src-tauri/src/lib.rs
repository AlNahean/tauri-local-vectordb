mod db;
mod pdf;
mod embeddings;

use db::{Database, run_migrations};
use std::sync::Mutex;
use tauri::Manager;

/// Database state wrapper for Tauri
pub struct DatabaseState {
    pub database: Database,
}

/// Setup SQLite extensions (sqlite-vec)
fn setup_sqlite_extensions() {
    unsafe {
        use sqlite_vec::sqlite3_vec_init;
        use rusqlite::ffi::sqlite3_auto_extension;
        sqlite3_auto_extension(Some(std::mem::transmute(
            sqlite3_vec_init as *const (),
        )));
    }
    println!("[SETUP] SQLite extensions configured");
}

mod commands {
    use super::DatabaseState;
    use crate::db::models::{self, Document, PartialDocument, SearchResult};
    use crate::{embeddings, pdf};
    use std::sync::Mutex;
    use tauri::State;
    use uuid::Uuid;

    /// Tauri command: Upload a document
    #[tauri::command]
    pub fn upload_document(
        state: State<'_, Mutex<DatabaseState>>,
        name: String,
        path: String,
        doc_type: String,
        project_id: String,
    ) -> Result<String, String> {
        let state = state.lock().unwrap();
        let doc_id = Uuid::new_v4().to_string();

        let partial_doc = PartialDocument {
            id: doc_id.clone(),
            name,
            path,
            doc_type,
            project_id,
        };

        match models::insert_document(&state.database, &partial_doc) {
            Ok(_) => {
                println!("[COMMAND] Document uploaded: {}", doc_id);
                Ok(doc_id)
            }
            Err(e) => {
                eprintln!("[COMMAND] Error uploading document: {}", e);
                Err("Failed to upload document".to_string())
            }
        }
    }

    /// Tauri command: Get all documents
    #[tauri::command]
    pub fn get_all_documents(
        state: State<'_, Mutex<DatabaseState>>,
    ) -> Result<Vec<Document>, String> {
        let state = state.lock().unwrap();
        models::get_documents(&state.database)
            .map_err(|e| format!("Failed to get documents: {}", e))
    }

    /// Tauri command: Extract PDF and generate embeddings
    #[tauri::command]
    pub async fn process_document_embeddings(
        state: State<'_, Mutex<DatabaseState>>,
        document_id: String,
        file_path: String,
    ) -> Result<usize, String> {
        // Extract and chunk PDF
        let chunks = pdf::extract_and_chunk_pdf(&file_path)
            .map_err(|e| e.to_string())?;

        println!("[COMMAND] Extracted {} chunks from PDF", chunks.len());

        // Generate embeddings
        let embeddings = embeddings::generate_embeddings_for_chunks(chunks.clone())
            .await
            .map_err(|e| e.to_string())?;

        println!("[COMMAND] Generated {} embeddings", embeddings.len());

        // Store embeddings
        let state = state.lock().unwrap();
        let mut embedding_count = 0;

        for (idx, (chunk, embedding)) in chunks.iter().zip(embeddings.iter()).enumerate() {
            let embedding_id = Uuid::new_v4().to_string();
            if let Err(e) = models::insert_embedding(
                &state.database,
                &embedding_id,
                embedding,
                &document_id,
                chunk,
                idx as i32,
            ) {
                eprintln!("[COMMAND] Error storing embedding: {}", e);
            } else {
                embedding_count += 1;
            }
        }

        Ok(embedding_count)
    }

    /// Tauri command: Search embeddings
    #[tauri::command]
    pub async fn search_embeddings_command(
        state: State<'_, Mutex<DatabaseState>>,
        query: String,
    ) -> Result<Vec<SearchResult>, String> {
        // Generate embedding for query
        let query_embedding = embeddings::generate_embedding_for_text(&query)
            .await
            .map_err(|e| e.to_string())?;

        // Search
        let state = state.lock().unwrap();
        models::search_embeddings(&state.database, &query_embedding, 10)
            .map_err(|e| format!("Search failed: {}", e))
    }

    /// Tauri command: Add text document directly
    #[tauri::command]
    pub async fn add_text_document(
        state: State<'_, Mutex<DatabaseState>>,
        title: String,
        text: String,
    ) -> Result<(String, usize), String> {
        let chunks = pdf::chunk_text(&text);
        println!("[COMMAND] Extracted {} chunks from text", chunks.len());

        let embeddings = embeddings::generate_embeddings_for_chunks(chunks.clone())
            .await
            .map_err(|e| format!("Failed to generate embeddings: {}", e))?;

        println!("[COMMAND] Generated {} embeddings", embeddings.len());

        let state = state.lock().unwrap();

        // Ensure default project exists (ignore if already exists)
        let _ = state.database.execute_sql(
            "INSERT OR IGNORE INTO projects (id, name, color, date_created) VALUES ('default-project', 'Default Project', '#000000', datetime('now'))"
        );

        let doc_id = Uuid::new_v4().to_string();
        let partial_doc = PartialDocument {
            id: doc_id.clone(),
            name: title,
            path: "text-input".to_string(),
            doc_type: "txt".to_string(),
            project_id: "default-project".to_string(),
        };

        models::insert_document(&state.database, &partial_doc)
            .map_err(|e| format!("Failed to save document: {}", e))?;

        let mut embedding_count = 0;
        for (idx, (chunk, embedding)) in chunks.iter().zip(embeddings.iter()).enumerate() {
            let embedding_id = Uuid::new_v4().to_string();
            if let Err(e) = models::insert_embedding(
                &state.database,
                &embedding_id,
                embedding,
                &doc_id,
                chunk,
                idx as i32,
            ) {
                eprintln!("[COMMAND] Error storing embedding: {}", e);
            } else {
                embedding_count += 1;
            }
        }

        Ok((doc_id, embedding_count))
    }

    /// Tauri command: Get documents by project
    #[tauri::command]
    pub fn get_documents_by_project(
        state: State<'_, Mutex<DatabaseState>>,
        project_id: String,
    ) -> Result<Vec<Document>, String> {
        let state = state.lock().unwrap();
        models::get_documents_by_project(&state.database, &project_id)
            .map_err(|e| format!("Failed to get documents: {}", e))
    }

    /// Tauri command: Get all chunks and vectors for a document
    #[tauri::command]
    pub fn get_document_chunks(
        state: State<'_, Mutex<DatabaseState>>,
        document_id: String,
    ) -> Result<Vec<models::DocumentChunk>, String> {
        let state = state.lock().unwrap();
        models::get_document_chunks(&state.database, &document_id)
            .map_err(|e| format!("Failed to get chunks: {}", e))
    }

    /// Tauri command: Clear all database content
    #[tauri::command]
    pub fn clear_database(
        state: State<'_, Mutex<DatabaseState>>
    ) -> Result<(), String> {
        let state = state.lock().unwrap();
        
        state.database.execute_sql(
            "DELETE FROM embeddings;
             DELETE FROM embeddings_metadata;
             DELETE FROM documents;
             DELETE FROM projects;"
        ).map_err(|e| format!("Failed to clear database: {}", e))
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    setup_sqlite_extensions();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        .setup(|app| {
            // Get app local data directory
            let app_data_dir = app
                .path()
                .app_local_data_dir()
                .expect("Failed to get app local data directory");

            println!("[SETUP] App data directory: {:?}", app_data_dir);

            // Create database connection
            let result = Database::new(&app_data_dir);
            match result {
                Ok(db) => {
                    db.check_version();

                    println!("[SETUP] Starting migrations...");
                    run_migrations(&db, &app_data_dir);
                    
                    // Create the virtual table for sqlite-vec embeddings (since Drizzle doesn't generate this automatically)
                    if let Err(e) = db.execute_sql("CREATE VIRTUAL TABLE IF NOT EXISTS embeddings USING vec0(embedding float[768]);") {
                        eprintln!("[SETUP] Failed to create embeddings virtual table: {}", e);
                    }

                    println!("[SETUP] Migrations finished");

                    // Store database in app state
                    app.manage(Mutex::new(DatabaseState { database: db }));
                    println!("[SETUP] Database initialized and managed in app state");
                }
                Err(e) => {
                    eprintln!("[SETUP] Database initialization failed: {}", e);
                }
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::upload_document,
            commands::get_all_documents,
            commands::process_document_embeddings,
            commands::search_embeddings_command,
            commands::get_documents_by_project,
            commands::add_text_document,
            commands::get_document_chunks,
            commands::clear_database,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

