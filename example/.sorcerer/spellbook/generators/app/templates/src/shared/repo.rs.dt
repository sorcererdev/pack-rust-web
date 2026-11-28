//! The one error every repository port returns: what went wrong in storage, in plain terms.

/// Why a repository could not do what it was asked.
#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    /// A row with the same unique value is there already (an email taken, say). It carries the
    /// columns of the unique index that refused it, as the database names them: `["user_id",
    /// "name"]`, or none when its message did not say.
    #[error("already there: {}", .0.join(", "))]
    Conflict(Vec<String>),
    /// A stored value no longer reads as the domain type it was written from.
    #[error("stored data does not read back: {0}")]
    Corrupt(String),
    /// The database failed: down, locked, or the SQL is wrong.
    #[error("storage failed: {0}")]
    Storage(String),
}

impl From<sqlx::Error> for RepoError {
    fn from(error: sqlx::Error) -> RepoError {
        match &error {
            sqlx::Error::Database(database) if database.is_unique_violation() => {
                RepoError::Conflict(conflicting_columns(database.message()))
            }
            _ => RepoError::Storage(error.to_string()),
        }
    }
}

/// The columns SQLite names in the message of a unique index that refused a row, without
/// their table. A message it cannot read gives none, never a panic.
///
/// Example: `UNIQUE constraint failed: exercises.user_id, exercises.name` gives `["user_id",
/// "name"]`; `disk I/O error` gives `[]`.
pub fn conflicting_columns(message: &str) -> Vec<String> {
    message
        .split_once("UNIQUE constraint failed:")
        .map(|(_, columns)| {
            columns
                .split(',')
                .map(|column| column.trim())
                .map(|column| column.rsplit('.').next().unwrap_or(column))
                .filter(|column| !column.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "repo_test.rs"]
mod tests;
