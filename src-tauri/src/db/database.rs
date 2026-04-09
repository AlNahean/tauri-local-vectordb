use rusqlite::{Connection, Result};
use std::path::PathBuf;
use std::fs;
use crate::db::errors::DatabaseError;

pub struct Database {
    pub connection: Connection,
}

impl Database {
    /// Create a new database connection
    pub fn new(app_local_path: &PathBuf) -> Result<Database, DatabaseError> {
        // Create DB folder if necessary
        let db_folder_path = app_local_path.join("db");
        if !db_folder_path.exists() {
            fs::create_dir_all(&db_folder_path)
                .map_err(|e| DatabaseError::FileError(format!("Couldn't create DB folder: {}", e)))?;
        }

        // Get the path to DB
        let path = db_folder_path.join("vectordb.db3");
        println!("[DB] Database file path: {}", path.display());

        let result = Connection::open(&path);

        match result {
            Ok(connection) => {
                println!("[DB] Connection established successfully");
                let db = Database { connection };
                Ok(db)
            }
            Err(error) => {
                println!("[DB] Couldn't open SQLite DB: {}", error);
                Err(DatabaseError::ConnectionFailed(format!(
                    "Failed to connect: {}",
                    error
                )))
            }
        }
    }

    /// Execute raw SQL (useful for DDL statements)
    pub fn execute_sql(&self, sql: &str) -> Result<(), rusqlite::Error> {
        let one_line = sql.replace('\n', " ").replace('\t', " ");
        let preview: String = one_line.chars().take(70).collect();
        let suffix = if one_line.chars().count() > 70 { "..." } else { "" };
        
        println!("[DB] Executing SQL: {}{}", preview, suffix);
        self.connection.execute_batch(sql)
    }

    /// Check SQLite version
    pub fn check_version(&self) {
        let version: String = self
            .connection
            .query_row("SELECT sqlite_version();", [], |row| row.get(0))
            .unwrap_or_else(|_| "unknown".to_string());
        println!("[DB] SQLite version: {}", version);
    }
}
