//! Where a person's exercises are kept.

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::shared::repo::RepoError;

/// A person's exercises: every method reads or writes the rows of one user only.
/// `SqliteExerciseRepo` keeps them in SQLite; a use case takes it as `&dyn ExerciseRepo`.
#[async_trait]
pub trait ExerciseRepo: Send + Sync {
    /// The user's exercises, newest first: at most `limit` of them, after skipping
    /// `offset`.
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Exercise>, RepoError>;

    /// The user's exercise with this id; `None` when there is none, or it is another
    /// person's.
    async fn get(&self, user: &UserId, id: ExerciseId) -> Result<Option<Exercise>, RepoError>;

    /// Keeps a new exercise of the user's.
    async fn insert(&self, user: &UserId, exercise: &Exercise) -> Result<(), RepoError>;

    /// Writes the exercise's fields over the stored row; `false` when the user has no
    /// row with its id (nothing is written).
    async fn update(&self, user: &UserId, exercise: &Exercise) -> Result<bool, RepoError>;

    /// Removes the user's exercise with this id; `false` when there was none.
    async fn delete(&self, user: &UserId, id: ExerciseId) -> Result<bool, RepoError>;
}
