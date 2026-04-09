use std::fmt;
use std::error::Error;

/// Custom error type for database operations
#[derive(Debug)]
pub enum DatabaseError {
    ConnectionFailed(String),
    QueryFailed(String),
    FileError(String),
    EmbeddingError(String),
    PdfError(String),
    NotFound(String),
    Other(String),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DatabaseError::ConnectionFailed(msg) => write!(f, "Connection failed: {}", msg),
            DatabaseError::QueryFailed(msg) => write!(f, "Query failed: {}", msg),
            DatabaseError::FileError(msg) => write!(f, "File error: {}", msg),
            DatabaseError::EmbeddingError(msg) => write!(f, "Embedding error: {}", msg),
            DatabaseError::PdfError(msg) => write!(f, "PDF error: {}", msg),
            DatabaseError::NotFound(msg) => write!(f, "Not found: {}", msg),
            DatabaseError::Other(msg) => write!(f, "An unexpected error occurred: {}", msg),
        }
    }
}

impl Error for DatabaseError {}

// Convert rusqlite errors to our custom error
impl From<rusqlite::Error> for DatabaseError {
    fn from(err: rusqlite::Error) -> Self {
        DatabaseError::QueryFailed(err.to_string())
    }
}
