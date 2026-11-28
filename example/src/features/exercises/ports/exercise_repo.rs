//! Exercise repo.

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::shared::repo::RepoError;

/// `spellbook new adapter` implements it in SQLite; a use case takes it as `&dyn ExerciseRepo`.
#[async_trait]
pub trait ExerciseRepo: Send + Sync {
    /// The user's exercises, by name.
    async fn list(&self, user: &UserId) -> Result<Vec<Exercise>, RepoError>;

    /// Keeps a new exercise of the user's.
    async fn insert(&self, user: &UserId, exercise: &Exercise) -> Result<(), RepoError>;
}
