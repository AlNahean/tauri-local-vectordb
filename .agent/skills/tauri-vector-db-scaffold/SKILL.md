---
name: tauri-vector-db-scaffold
description: Implements a local, offline vector database in a Tauri application using SQLite, the sqlite-vec extension, rusqlite, and Drizzle ORM for migrations. Use this skill when the user asks to add vector search, document embeddings storage, or a local vector DB to their Tauri app.
---

# Tauri Vector Database Scaffold Skill

This skill guides the implementation of a local vector database within a Tauri app. It uses `rusqlite` to load the `sqlite-vec` extension on the Rust backend, and uses `Drizzle ORM` on the JavaScript frontend for schema management and generating migrations.

## Goal
To scaffold a cross-platform, local vector database capable of storing and querying LLM embeddings without relying on the default Tauri SQL plugin.

## Constraints & Architectural Rules
1. **Do NOT use `@tauri-apps/plugin-sql` or `sqlx`**. You must use the `rusqlite` crate on the Rust side to support `sqlite3_auto_extension` for `sqlite-vec`.
2. **Migration System**: Use Drizzle ORM to generate `.sql` migration files. The Rust backend will read these files, split them by Drizzle's `--> statement-breakpoint`, and execute them using `rusqlite`.
3. **Vector Table Structure**: `sqlite-vec` virtual tables (`CREATE VIRTUAL TABLE embeddings USING vec0(...)`) do not support standard foreign keys. You must create a standard metadata table using Drizzle, and a separate virtual table for the vectors.
4. **Dates**: Always store dates as `TEXT` in ISO8601 format using `DATETIME('now')` in SQLite to ensure proper sorting. Do not use UNIX integers.
5. **State Management**: The database connection must be stored in Tauri's global state using a `Mutex`.

## Instructions

1. **Rust Dependencies**:
   Ensure `rusqlite`, `sqlite-vec`, and `serde` (with derive feature) are added to `src-tauri/Cargo.toml`.

2. **Scaffold the Database Core**:
   Read the boilerplate in `resources/database_boilerplate.rs`. Create a `db.rs` file in the Tauri src directory and adapt this boilerplate. It includes the `sqlite3_auto_extension` setup and the migration runner logic.

3. **Frontend Schema & Migrations**:
   Read `examples/schema.ts` to understand how to structure Drizzle ORM tables. Generate the Drizzle migrations and ensure they output to a dedicated `migrations` folder (e.g., `src-tauri/db/migrations`).
   
4. **Bundle Migrations**:
   Update `tauri.conf.json` to include the migrations directory in the `bundle.resources` array so they are available in production.

5. **Expose Tauri Commands**:
   Read `examples/tauri_command.rs` to see how to access the database state via `State<'_, Mutex<DatabaseState>>`. Create necessary commands for inserting and querying embeddings using named parameters (e.g., `named_params!`).

## Example Usage
**User**: "Add a vector database to store document chunks in my Tauri app."
**Agent**:
1. Creates the Drizzle schema for documents and metadata.
2. Scaffolds `database.rs` using the provided resources.
3. Wires up `setup_sqlite_extensions()` and the `DatabaseState` inside `tauri::Builder::default().setup(...)` in `main.rs`.
