import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import type { SearchResult } from "@/types";

interface EmbeddingSearchProps {
    onResults?: (results: SearchResult[]) => void;
}

export function EmbeddingSearch({ onResults }: EmbeddingSearchProps) {
    const [query, setQuery] = useState("");
    const [isSearching, setIsSearching] = useState(false);
    const [results, setResults] = useState<SearchResult[]>([]);
    const [status, setStatus] = useState("");

    const handleSearch = async () => {
        if (!query.trim()) {
            setStatus("Please enter a search query");
            return;
        }

        setIsSearching(true);
        setStatus("Searching...");

        try {
            const searchResults: SearchResult[] = await invoke(
                "search_embeddings_command",
                {
                    query: query,
                }
            );

            setResults(searchResults);
            setStatus(`Found ${searchResults.length} results`);
            onResults?.(searchResults);
        } catch (error) {
            setStatus(`Error: ${error}`);
            console.error("Search failed:", error);
            setResults([]);
        } finally {
            setIsSearching(false);
        }
    };

    const handleKeyPress = (e: React.KeyboardEvent) => {
        if (e.key === "Enter" && !isSearching) {
            handleSearch();
        }
    };

    return (
        <div className="w-full space-y-4">
            <Card>
                <CardHeader>
                    <CardTitle>Search Documents</CardTitle>
                    <CardDescription>
                        Search your documents using semantic similarity
                    </CardDescription>
                </CardHeader>
                <CardContent className="space-y-4">
                    <div className="flex gap-2">
                        <Input
                            type="text"
                            placeholder="Enter search query..."
                            value={query}
                            onChange={(e) => setQuery(e.target.value)}
                            onKeyPress={handleKeyPress}
                            disabled={isSearching}
                            className="flex-1"
                        />
                        <Button onClick={handleSearch} disabled={isSearching} className="px-8">
                            {isSearching ? "Searching..." : "Search"}
                        </Button>
                    </div>

                    {status && (
                        <div
                            className={`p-3 rounded text-sm ${status.includes("Found")
                                    ? "bg-green-100 text-green-800"
                                    : status.includes("Error")
                                        ? "bg-red-100 text-red-800"
                                        : "bg-blue-100 text-blue-800"
                                }`}
                        >
                            {status}
                        </div>
                    )}
                </CardContent>
            </Card>

            {results.length > 0 && (
                <Card>
                    <CardHeader>
                        <CardTitle>Search Results</CardTitle>
                        <CardDescription>
                            Sorted by similarity distance (lower is better)
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <div className="space-y-3">
                            {results.map((result, idx) => (
                                <div
                                    key={result.embedding_id}
                                    className="p-3 border rounded-lg hover:bg-slate-50 transition"
                                >
                                    <div className="flex items-start justify-between mb-2">
                                        <div>
                                            <p className="font-semibold text-sm">Result #{idx + 1}</p>
                                            <p className="text-xs text-slate-600">
                                                Document: {result.document_id} | Chunk {result.chunk_index}
                                            </p>
                                        </div>
                                        <div className="text-right">
                                            <p className="text-xs text-slate-600">Distance:</p>
                                            <p className="font-semibold text-sm">
                                                {result.distance.toFixed(4)}
                                            </p>
                                        </div>
                                    </div>
                                    <p className="text-sm text-slate-700 line-clamp-3">
                                        {result.chunk_text}
                                    </p>
                                </div>
                            ))}
                        </div>
                    </CardContent>
                </Card>
            )}
        </div>
    );
}
