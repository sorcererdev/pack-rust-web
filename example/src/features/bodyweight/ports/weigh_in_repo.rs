//! Where a person's bodyweight are kept.

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::bodyweight::domain::weigh_in::WeighIn;
use crate::features::bodyweight::domain::weigh_in::WeighInId;
use crate::shared::repo::RepoError;

/// A person's bodyweight: every method reads or writes the rows of one user only.
/// `SqliteWeighInRepo` keeps them in SQLite; a use case takes it as `&dyn WeighInRepo`.
#[async_trait]
pub trait WeighInRepo: Send + Sync {
    /// The user's bodyweight, newest first: at most `limit` of them, after skipping
    /// `offset`.
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<WeighIn>, RepoError>;

    /// The user's weigh in with this id; `None` when there is none, or it is another
    /// person's.
    async fn get(&self, user: &UserId, id: WeighInId) -> Result<Option<WeighIn>, RepoError>;

    /// Keeps a new weigh in of the user's.
    async fn insert(&self, user: &UserId, weigh_in: &WeighIn) -> Result<(), RepoError>;

    /// Writes the weigh in's fields over the stored row; `false` when the user has no
    /// row with its id (nothing is written).
    async fn update(&self, user: &UserId, weigh_in: &WeighIn) -> Result<bool, RepoError>;

    /// Removes the user's weigh in with this id; `false` when there was none.
    async fn delete(&self, user: &UserId, id: WeighInId) -> Result<bool, RepoError>;
}
