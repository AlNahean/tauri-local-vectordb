export type DocumentType = "pdf" | "md";

export interface Document {
  id: string;
  name: string;
  path: string;
  doc_type: DocumentType;
  project_id: string;
  date_created: string;
  date_added: string;
}

export interface DocumentChunk {
  id: string;
  chunk_text: string;
  chunk_index: number;
  vector: number[];
}

export interface SearchResult {
  document_id: string;
  chunk_text: string;
  chunk_index: number;
  distance: number;
  embedding_id: string;
}

export interface UploadResponse {
  document_id: string;
  embedding_count: number;
}
