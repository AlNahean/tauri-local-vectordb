import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";

interface DocumentUploadProps {
    onUploadComplete?: (documentId: string, embeddingCount: number) => void;
}

export function DocumentUpload({ onUploadComplete }: DocumentUploadProps) {
    const [isLoading, setIsLoading] = useState(false);
    const [title, setTitle] = useState("");
    const [text, setText] = useState("");
    const [status, setStatus] = useState<string>("");

    const handleUpload = async () => {
        if (!title.trim() || !text.trim()) {
            setStatus("Please provide a title and text content");
            return;
        }

        setIsLoading(true);
        setStatus("Chunking and vectorizing...");

        try {
            const result: [string, number] = await invoke("add_text_document", {
                title,
                text,
            });

            setStatus(
                `Success! Generated ${result[1]} embeddings for "${title}"`
            );
            setTitle("");
            setText("");
            onUploadComplete?.(result[0], result[1]);
        } catch (error) {
            setStatus(`Error: ${error}`);
            console.error("Upload failed:", error);
        } finally {
            setIsLoading(false);
        }
    };

    return (
        <Card className="w-full">
            <CardHeader>
                <CardTitle>Add Text Document</CardTitle>
                <CardDescription>Enter some text to chunk and vectorize</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
                <div className="space-y-2">
                    <label className="block text-sm font-medium">Document Title</label>
                    <Input
                        type="text"
                        placeholder="Enter title..."
                        value={title}
                        onChange={(e) => setTitle(e.target.value)}
                        disabled={isLoading}
                    />
                </div>

                <div className="space-y-2">
                    <label className="block text-sm font-medium">Text Content</label>
                    <textarea
                        className="flex min-h-[150px] w-full rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-xs placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 dark:bg-input/30"
                        placeholder="Paste your text here..."
                        value={text}
                        onChange={(e) => setText(e.target.value)}
                        disabled={isLoading}
                    />
                </div>

                <Button
                    onClick={handleUpload}
                    disabled={!title.trim() || !text.trim() || isLoading}
                    className="w-full"
                >
                    {isLoading ? "Processing..." : "Chunk & Vectorize"}
                </Button>

                {status && (
                    <div
                        className={`p-3 rounded text-sm ${status.includes("Success")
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
    );
}
