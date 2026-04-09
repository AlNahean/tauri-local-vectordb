// src/components/DocumentList.tsx

import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import type { Document, DocumentChunk } from "@/types";

interface DocumentListProps {
    refreshTrigger?: number;
}

export function DocumentList({ refreshTrigger = 0 }: DocumentListProps) {
    const [documents, setDocuments] = useState<Document[]>([]);
    const [isLoading, setIsLoading] = useState(true);
    const [error, setError] = useState("");
    const [isClearingDb, setIsClearingDb] = useState(false);

    // State for viewing chunks
    const [expandedDocId, setExpandedDocId] = useState<string | null>(null);
    const [docChunks, setDocChunks] = useState<Record<string, DocumentChunk[]>>({});
    const [isLoadingChunks, setIsLoadingChunks] = useState(false);

    useEffect(() => {
        loadDocuments();
    }, [refreshTrigger]);

    const loadDocuments = async () => {
        setIsLoading(true);
        setError("");

        try {
            const docs: Document[] = await invoke("get_all_documents");
            setDocuments(docs);
        } catch (err) {
            setError(`Failed to load documents: ${err}`);
            console.error("Load failed:", err);
        } finally {
            setIsLoading(false);
        }
    };

    const handleClearDatabase = async () => {
        if (!confirm("Are you sure you want to clear the entire database? This cannot be undone.")) return;

        setIsClearingDb(true);
        try {
            await invoke("clear_database");
            setDocuments([]);
            setDocChunks({});
            setExpandedDocId(null);
        } catch (err) {
            console.error("Failed to clear database:", err);
            setError(`Failed to clear database: ${err}`);
        } finally {
            setIsClearingDb(false);
        }
    };

    const toggleChunks = async (docId: string) => {
        if (expandedDocId === docId) {
            setExpandedDocId(null);
            return;
        }
        setExpandedDocId(docId);

        if (!docChunks[docId]) {
            setIsLoadingChunks(true);
            try {
                const chunks: DocumentChunk[] = await invoke("get_document_chunks", { documentId: docId });
                setDocChunks((prev) => ({ ...prev, [docId]: chunks }));
            } catch (err) {
                console.error("Failed to load chunks:", err);
            } finally {
                setIsLoadingChunks(false);
            }
        }
    };

    return (
        <Card className="w-full">
            <CardHeader>
                <CardTitle>Documents</CardTitle>
                <CardDescription>All uploaded documents in your vector database</CardDescription>
                <CardAction>
                    <Button
                        variant="destructive"
                        size="sm"
                        onClick={handleClearDatabase}
                        disabled={isClearingDb || isLoading || documents.length === 0}
                    >
                        {isClearingDb ? "Clearing..." : "Clear DB"}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                {isLoading && (
                    <div className="text-center text-slate-500">Loading documents...</div>
                )}

                {error && (
                    <div className="p-3 rounded bg-red-100 text-red-800 text-sm mb-4">{error}</div>
                )}

                {!isLoading && documents.length === 0 && (
                    <div className="text-center text-slate-500">
                        No documents yet. Upload one to get started!
                    </div>
                )}

                {!isLoading && documents.length > 0 && (
                    <div className="space-y-4">
                        {documents.map((doc) => (
                            <div
                                key={doc.id}
                                className="p-4 border rounded-lg hover:bg-slate-50/50 dark:hover:bg-slate-800/50 transition bg-white dark:bg-slate-900"
                            >
                                <div className="flex items-start justify-between">
                                    <div className="flex-1">
                                        <p className="font-semibold text-base mb-1">{doc.name}</p>
                                        <p className="text-xs text-slate-500 mb-2">
                                            Project: {doc.project_id}
                                        </p>
                                        <div className="flex items-center gap-2">
                                            <Badge variant="outline" className="text-xs">
                                                {doc.doc_type.toUpperCase()}
                                            </Badge>
                                            <span className="text-xs text-slate-500">
                                                Added: {new Date(doc.date_added).toLocaleDateString()}
                                            </span>
                                        </div>
                                    </div>
                                    <div className="text-right flex flex-col items-end gap-2">
                                        <p className="text-xs text-slate-400 font-mono">
                                            {doc.id.substring(0, 8)}...
                                        </p>
                                        <Button variant="outline" size="sm" onClick={() => toggleChunks(doc.id)}>
                                            {expandedDocId === doc.id ? "Hide Chunks" : "View Chunks"}
                                        </Button>
                                    </div>
                                </div>

                                {/* Chunks View */}
                                {expandedDocId === doc.id && (
                                    <div className="mt-4 pt-4 border-t border-slate-100 dark:border-slate-800">
                                        <h4 className="text-sm font-semibold mb-3">Embedding Chunks</h4>

                                        {isLoadingChunks && !docChunks[doc.id] ? (
                                            <div className="text-xs text-slate-500">Loading chunks & vectors...</div>
                                        ) : (
                                            <div className="space-y-3 max-h-96 overflow-y-auto pr-2">
                                                {docChunks[doc.id]?.map((chunk) => (
                                                    <div key={chunk.id} className="bg-slate-50 dark:bg-slate-800/50 p-3 rounded-md text-sm border border-slate-100 dark:border-slate-800">
                                                        <div className="font-semibold text-xs mb-1 text-slate-500">
                                                            Chunk #{chunk.chunk_index}
                                                        </div>
                                                        <p className="text-slate-700 dark:text-slate-300 mb-3 text-xs leading-relaxed">
                                                            {chunk.chunk_text}
                                                        </p>
                                                        <div className="bg-slate-950 text-slate-400 p-2 rounded text-[10px] font-mono overflow-x-auto whitespace-nowrap">
                                                            <span className="text-indigo-400 font-semibold mb-1 block">Vector Representation ({chunk.vector.length}d):</span>[{chunk.vector.slice(0, 8).map(v => v.toFixed(3)).join(", ")} ... {chunk.vector.slice(-4).map(v => v.toFixed(3)).join(", ")}]
                                                        </div>
                                                    </div>
                                                ))}
                                            </div>
                                        )}
                                    </div>
                                )}
                            </div>
                        ))}
                    </div>
                )}
            </CardContent>
        </Card>
    );
}