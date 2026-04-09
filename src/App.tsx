import { useState } from "react";
import { Badge } from "@/components/ui/badge";
import { DocumentUpload } from "@/components/DocumentUpload";
import { EmbeddingSearch } from "@/components/EmbeddingSearch";
import { DocumentList } from "@/components/DocumentList";
import type { SearchResult } from "@/types";

function App() {
  const [refreshTrigger, setRefreshTrigger] = useState(0);
  const [searchResults, setSearchResults] = useState<SearchResult[]>([]);

  const handleUploadComplete = (documentId: string, embeddingCount: number) => {
    console.log(`Document ${documentId} processed with ${embeddingCount} embeddings`);
    // Trigger document list refresh
    setRefreshTrigger((prev) => prev + 1);
  };

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-900 via-slate-800 to-slate-900 flex flex-col items-center justify-center p-8">
      <div className="max-w-4xl w-full space-y-8">
        {/* Header */}
        <div className="text-center space-y-4">
          <h1 className="text-5xl font-bold tracking-tight text-white">
            Local Vector Database
          </h1>
          <p className="text-xl text-slate-400">
            Demo: Text to Embeddings to Search using Tauri + SQLite + Ollama
          </p>
          <div className="flex justify-center gap-2 flex-wrap">
            <Badge variant="secondary">Tauri v2</Badge>
            <Badge variant="secondary">SQLite + sqlite-vec</Badge>
            <Badge variant="secondary">Ollama</Badge>
            <Badge variant="secondary">React 18</Badge>
          </div>
        </div>

        {/* Main Content */}
        <div className="space-y-6">
          {/* Upload Section */}
          <div className="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-lg p-6">
            <DocumentUpload onUploadComplete={handleUploadComplete} />
          </div>

          {/* Search Section */}
          <div className="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-lg p-6">
            <EmbeddingSearch onResults={setSearchResults} />
          </div>

          {/* Documents List */}
          <div className="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-lg p-6">
            <DocumentList refreshTrigger={refreshTrigger} />
          </div>
        </div>

        {/* Info Section */}
        <div className="grid md:grid-cols-2 gap-4 mt-8">
          <div className="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-lg p-6">
            <h3 className="font-semibold text-white mb-3">How it works</h3>
            <ul className="text-sm text-slate-300 space-y-2">
              <li>📄 Paste text content</li>
              <li>✂️ Text is chunked automatically</li>
              <li>🧠 Embeddings generated via Ollama</li>
              <li>💾 Stored in SQLite with sqlite-vec</li>
              <li>🔍 Search using semantic similarity</li>
            </ul>
          </div>

          <div className="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-lg p-6">
            <h3 className="font-semibold text-white mb-3">Requirements</h3>
            <ul className="text-sm text-slate-300 space-y-2">
              <li>✅ Ollama running locally</li>
              <li>✅ nomic-embed-text model</li>
              <li>✅ SQLite database</li>
              <li>✅ ~1GB disk space</li>
            </ul>
          </div>
        </div>

        {/* Footer */}
        <div className="text-center text-sm text-slate-500 py-8">
          <p>Database stored in: ~/.local/share/com.sukunai.app/db/</p>
          <p>For more info, see the Tauri documentation</p>
        </div>
      </div>
    </div>
  );
}

export default App;

