//! The one error every repository port returns: what went wrong in storage, in plain terms.

/// Why a repository could not do what it was asked.
#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    /// A row with the same unique value is there already (an email taken, say).
    #[error("already there")]
    Conflict,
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
                RepoError::Conflict
            }
            _ => RepoError::Storage(error.to_string()),
        }
    }
}
