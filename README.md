
# tauri-local-vectordb

Initialized securely by ProjectHub
====

# 🧠 Local Vector DB Desktop App

A blazing-fast, cross-platform desktop application that demonstrates how to build a **100% local, offline Vector Database** using Tauri v2, SQLite (`sqlite-vec`), and local LLM embeddings via Ollama.

Store text, automatically generate semantic embeddings, and perform fast similarity searches without ever sending your data to the cloud.

![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri)
![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-18-61DAFB?logo=react&logoColor=black)
![Bun](https://img.shields.io/badge/Bun-1.0-000000?logo=bun)
![SQLite](https://img.shields.io/badge/SQLite_&_sqlite--vec-003B57?logo=sqlite)
![Ollama](https://img.shields.io/badge/Ollama-Local_AI-black)

## ✨ Features

- **📝 Direct Text Processing:** Paste text to automatically chunk and process it.
- **🧠 Local Embeddings:** Uses Ollama running `nomic-embed-text` to generate 768-dimensional vectors locally.
- **💾 Offline Storage:** Stores raw text metadata in SQLite and vectors in a `sqlite-vec` virtual table.
- **🔍 Semantic Search:** Search through your documents using Cosine Similarity matching.
- **🔬 Inspector View:** Click "View Chunks" on any document to inspect the exact text chunks and their underlying 768d vector arrays.
- **🗑️ Database Management:** Easily wipe the local database with a built-in "Clear DB" function.

## 🏗️ Tech Stack

### Frontend

- **Framework:** React 18 & TypeScript
- **Styling:** Tailwind CSS v4 & shadcn/ui (glassmorphism design)
- **Bundler:** Bun (Native HTML imports & HMR via `Bun.serve()`)
- **Schema Management:** Drizzle ORM (used for generating migration schemas)

### Backend

- **Framework:** Tauri v2 (Rust)
- **Database:** `rusqlite` coupled with the `sqlite-vec` extension for vector operations.
- **AI Interface:** `reqwest` to securely communicate with the local Ollama API.

## 🚀 Prerequisites

Before you begin, ensure you have the following installed:

1. **[Bun](https://bun.sh/):** A fast all-in-one JavaScript runtime.
2. **[Rust & Tauri Prerequisites](https://tauri.app/v1/guides/getting-started/prerequisites):** Cargo, Rust, and the OS-specific build tools.
3. **[Ollama](https://ollama.com/):** For running the embedding model locally.

**Important:** You must pull the correct embedding model via Ollama before running the app. Open your terminal and run:

```bash
ollama pull nomic-embed-text
```

## 🛠️ Getting Started

**1. Clone the repository and install dependencies:**

```bash
bun install
```

**2. Start the Development Server:**

```bash
bun run tauri:dev
```

*Note: This utilizes our custom `server.ts` powered by Bun to serve the React frontend while concurrently running the Tauri Rust backend.*

**3. Build for Production:**

```bash
bun run tauri:build
```

## 📂 Database Architecture

Because `sqlite-vec` virtual tables (`vec0`) don't support standard foreign keys or alter-table syntax out of the box, we use a hybrid approach:

1. **Drizzle ORM** manages standard relational metadata tables (`documents`, `embeddings_metadata`, `projects`).
2. **Rust Backend** intercepts migrations, runs them, and manually injects a `CREATE VIRTUAL TABLE embeddings USING vec0(embedding float[768]);` statement.
3. Every chunk's vector is stored in the virtual table, and its `rowid` is mapped back to the relational `embeddings_metadata` table for fast joining.

*Database files are automatically stored securely in your OS's local app data directory (`~/.local/share/com.sukunai.app/db/` on Linux/Mac, or `%APPDATA%\Local\com.sukunai.app\db\` on Windows).*

## 📄 License

This project is licensed under the MIT License.
