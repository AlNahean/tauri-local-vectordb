pub mod documents;
pub mod embeddings;

pub use documents::{Document, PartialDocument, insert_document, get_documents, get_documents_by_project};
pub use embeddings::{SearchResult, DocumentChunk, insert_embedding, search_embeddings, get_document_chunks};
