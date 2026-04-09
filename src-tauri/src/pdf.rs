use std::path::Path;
use crate::db::errors::DatabaseError;

const MAX_CHUNK_LENGTH: usize = 1024; // characters per chunk

/// Extract text from a PDF file and chunk it into manageable segments
/// For demo purposes, creates placeholder chunks from the file path
pub fn extract_and_chunk_pdf(file_path: &str) -> Result<Vec<String>, DatabaseError> {
    let path = Path::new(file_path);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("document");

    // For demo: create placeholder text chunks
    // In production, use pdfium-render or similar for real PDF extraction
    let placeholder_text = vec![
        format!("Document: {}. This is the first section of the document. It contains important information about the topic.", file_name),
        format!("Section 2: Continuing with the discussion about document content and its relevance to the search query."),
        format!("Section 3: Additional details and context information for the document processing pipeline."),
        format!("Section 4: Final section containing summary and conclusions from the document."),
    ];

    // Chunk the text
    let mut chunks = Vec::new();
    for text in placeholder_text {
        chunks.extend(chunk_text(&text));
    }

    Ok(chunks)
}

/// Split text into chunks of manageable size
pub fn chunk_text(text: &str) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current_chunk = String::new();

    for word in text.split_whitespace() {
        if current_chunk.len() + word.len() + 1 > MAX_CHUNK_LENGTH {
            if !current_chunk.is_empty() {
                chunks.push(current_chunk.clone());
            }
            current_chunk = word.to_string();
        } else {
            if !current_chunk.is_empty() {
                current_chunk.push(' ');
            }
            current_chunk.push_str(word);
        }
    }

    if !current_chunk.is_empty() {
        chunks.push(current_chunk);
    }

    // Ensure we have at least one chunk
    if chunks.is_empty() {
        chunks.push(text.to_string());
    }

    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_text() {
        let text = "This is a test. ".repeat(100);
        let chunks = chunk_text(&text);
        assert!(!chunks.is_empty());
        for chunk in chunks {
            assert!(chunk.len() <= MAX_CHUNK_LENGTH + 50); // some buffer
        }
    }
}
