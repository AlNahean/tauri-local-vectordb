use std::path::{Path, PathBuf};
use std::fs;
use std::env;
use crate::db::database::Database;

#[derive(Clone, Debug)]
pub struct Migration {
    pub filename: String,
    pub sql: String,
}

pub static MIGRATION_FILE_NAME: &str = "migration.txt";

/// Get migrations from disk (for development)
pub fn get_migrations_from_disk() -> Vec<Migration> {
    println!("[MIGRATIONS] Getting migrations from disk...");

    let current_dir = env::current_dir().expect("Couldn't get current path");
    let relative_folder_path = Path::new("../backend/db/migrations");
    let folder_path = current_dir.join(relative_folder_path);

    let mut migrations: Vec<Migration> = vec![];

    if let Ok(files) = fs::read_dir(folder_path) {
        let mut file_entries: Vec<_> = files
            .filter_map(|file| {
                file.ok().and_then(|f| {
                    let path = f.path();
                    let extension = path
                        .extension()
                        .and_then(std::ffi::OsStr::to_str)
                        .unwrap_or("");

                    if extension == "sql" {
                        Some((f.file_name().into_string().unwrap_or_default(), path))
                    } else {
                        None
                    }
                })
            })
            .collect();

        // Sort by filename (migrations are numbered)
        file_entries.sort_by(|a, b| a.0.cmp(&b.0));

        for (file_name, file_path) in file_entries {
            println!("[MIGRATIONS] Got migration: {}", &file_name);

            if let Ok(file_content) = fs::read_to_string(&file_path) {
                let new_migration = Migration {
                    filename: file_name,
                    sql: file_content,
                };
                migrations.push(new_migration);
            }
        }
    }

    migrations
}

/// Check the last migration that was run
fn check_last_migration(app_local_path: &PathBuf) -> String {
    let migration_file_path = app_local_path.join(MIGRATION_FILE_NAME);
    fs::read_to_string(migration_file_path).unwrap_or_default()
}

/// Filter migrations to get only the ones that need to run
fn filter_after(vec: &[Migration], target: &str) -> Vec<Migration> {
    let mut result = Vec::new();

    if let Some(target_index) = vec.iter().position(|s| s.filename == target) {
        for i in (target_index + 1)..vec.len() {
            result.push(vec[i].clone());
        }
    }

    result
}

/// Store the last migration that was run
fn store_new_migration(app_local_path: &PathBuf, migration_name: &str) {
    let migration_file_path = app_local_path.join(MIGRATION_FILE_NAME);
    let _ = fs::write(&migration_file_path, migration_name);
}

/// Split SQL statements by Drizzle breakpoints and execute them
fn split_sql_and_run(db: &Database, sql: &str) {
    let statements = sql.split("--> statement-breakpoint");
    let mut count = 0;

    for statement in statements {
        let trimmed = statement.trim();
        if !trimmed.is_empty() {
            if let Err(e) = db.execute_sql(trimmed) {
                eprintln!("[MIGRATIONS] Error executing statement: {}\nStatement: {}", e, trimmed);
            } else {
                count += 1;
            }
        }
    }
    
    println!("[MIGRATIONS] Successfully executed {} SQL statements", count);
}

/// Run all pending migrations
pub fn run_migrations(db: &Database, app_local_path: &PathBuf) {
    let last_migration = check_last_migration(&app_local_path);
    println!("[MIGRATIONS] Last migration: {}", last_migration);

    let mut migrations = get_migrations_from_disk();

    if !last_migration.is_empty() {
        println!("[MIGRATIONS] Detected last migration, filtering");
        migrations = filter_after(&migrations, &last_migration);
    }

    println!("[MIGRATIONS] Running {} pending migrations", migrations.len());

    let mut new_last_migration = last_migration;
    for migration in migrations {
        println!("[MIGRATIONS] Running migration: {}", migration.filename);
        split_sql_and_run(db, &migration.sql);
        new_last_migration = migration.filename;
    }

    store_new_migration(&app_local_path, &new_last_migration);
    println!("[MIGRATIONS] Migrations complete");
}
