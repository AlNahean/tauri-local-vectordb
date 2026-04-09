use serde_json::json;
use crate::db::errors::DatabaseError;

const OLLAMA_API_URL: &str = "http://localhost:11434/api/embeddings";
const EMBEDDING_MODEL: &str = "nomic-embed-text:latest";
const EMBEDDING_DIMENSION: usize = 768; // nomic-embed-text uses 768 dimensions

#[derive(Debug, Clone)]
pub struct EmbeddingResponse {
    pub embedding: Vec<f32>,
}

/// Generate embeddings for text chunks using Ollama
pub async fn generate_embeddings_for_chunks(
    chunks: Vec<String>,
) -> Result<Vec<Vec<f32>>, DatabaseError> {
    let mut all_embeddings = Vec::new();

    for chunk in chunks {
        let embedding = generate_embedding_for_text(&chunk).await?;
        all_embeddings.push(embedding);
    }

    Ok(all_embeddings)
}

/// Generate a single embedding for text using Ollama
pub async fn generate_embedding_for_text(text: &str) -> Result<Vec<f32>, DatabaseError> {
    let client = reqwest::Client::new();

    let payload = json!({
        "model": EMBEDDING_MODEL,
        "prompt": text,
    });

    let response = client
        .post(OLLAMA_API_URL)
        .json(&payload)
        .send()
        .await
        .map_err(|e| DatabaseError::EmbeddingError(format!("Failed to call Ollama API: {}", e)))?;

    if !response.status().is_success() {
        return Err(DatabaseError::EmbeddingError(format!(
            "Ollama API returned status: {}",
            response.status()
        )));
    }

    let response_data = response
        .json::<serde_json::Value>()
        .await
        .map_err(|e| DatabaseError::EmbeddingError(format!("Failed to parse response: {}", e)))?;

    let embedding = response_data
        .get("embedding")
        .and_then(|v| v.as_array())
        .ok_or_else(|| DatabaseError::EmbeddingError("No embedding in response".to_string()))?
        .iter()
        .map(|v| {
            v.as_f64()
                .ok_or_else(|| DatabaseError::EmbeddingError("Invalid embedding value".to_string()))
                .map(|f| f as f32)
        })
        .collect::<Result<Vec<f32>, DatabaseError>>()?;

    // Validate dimension
    if embedding.len() != EMBEDDING_DIMENSION {
        return Err(DatabaseError::EmbeddingError(format!(
            "Invalid embedding dimension: expected {}, got {}",
            EMBEDDING_DIMENSION,
            embedding.len()
        )));
    }

    Ok(embedding)
}

/// Normalize a vector (for cosine similarity)
pub fn normalize_vector(vec: &[f32]) -> Vec<f32> {
    let magnitude = vec.iter().map(|x| x * x).sum::<f32>().sqrt();
    if magnitude == 0.0 {
        vec.to_vec()
    } else {
        vec.iter().map(|x| x / magnitude).collect()
    }
}

/// Calculate cosine similarity between two vectors
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if mag_a == 0.0 || mag_b == 0.0 {
        0.0
    } else {
        dot_product / (mag_a * mag_b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        assert!((cosine_similarity(&a, &b) - 1.0).abs() < 0.001);

        let c = vec![0.0, 1.0, 0.0];
        assert!(cosine_similarity(&a, &c).abs() < 0.001);
    }

    #[test]
    fn test_normalize_vector() {
        let vec = vec![3.0, 4.0];
        let normalized = normalize_vector(&vec);
        let magnitude: f32 = normalized.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((magnitude - 1.0).abs() < 0.001);
    }
}
