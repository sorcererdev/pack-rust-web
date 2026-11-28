//! Where a person's sets are kept.

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::set::Set;
use crate::features::workouts::domain::set::SetId;
use crate::shared::repo::RepoError;

/// A person's sets: every method reads or writes the rows of one user only.
/// `SqliteSetRepo` keeps them in SQLite; a use case takes it as `&dyn SetRepo`.
#[async_trait]
pub trait SetRepo: Send + Sync {
    /// The user's sets, newest first: at most `limit` of them, after skipping
    /// `offset`.
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Set>, RepoError>;

    /// The user's set with this id; `None` when there is none, or it is another
    /// person's.
    async fn get(&self, user: &UserId, id: SetId) -> Result<Option<Set>, RepoError>;

    /// Keeps a new set of the user's.
    async fn insert(&self, user: &UserId, set: &Set) -> Result<(), RepoError>;

    /// Writes the set's fields over the stored row; `false` when the user has no
    /// row with its id (nothing is written).
    async fn update(&self, user: &UserId, set: &Set) -> Result<bool, RepoError>;

    /// Removes the user's set with this id; `false` when there was none.
    async fn delete(&self, user: &UserId, id: SetId) -> Result<bool, RepoError>;
}
