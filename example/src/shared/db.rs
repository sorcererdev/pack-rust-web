//! The SQLite database: opened (and created) at start-up, with every migration applied.

use std::path::Path;
use std::str::FromStr;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

/// Opens the database at `url`, creating the file and its folder when they are missing, and
/// applies the migrations in `migrations/` that have not run yet.
///
/// Example: `connect("sqlite:data/dev.db")` makes `data/dev.db` on the first run.
pub async fn connect(url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .foreign_keys(true);
    make_folder_for(options.get_filename())?;
    let pool = SqlitePoolOptions::new().connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}

fn make_folder_for(database_file: &Path) -> Result<(), sqlx::Error> {
    match database_file.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => {
            std::fs::create_dir_all(folder).map_err(sqlx::Error::Io)
        }
        _ => Ok(()),
    }
}

/// A fresh, migrated database in memory, for one test. `sqlite::memory:` is one database per
/// connection, so the pool holds exactly one connection.
#[cfg(test)]
pub async fn in_memory() -> SqlitePool {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")
        .expect("the in-memory url parses")
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .expect("an in-memory database opens");
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("the migrations apply");
    pool
}
