//! Where a person's milestones are kept.

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::milestone::Milestone;
use crate::features::projects::domain::milestone::MilestoneId;
use crate::shared::repo::RepoError;

/// A person's milestones: every method reads or writes the rows of one user only.
/// `SqliteMilestoneRepo` keeps them in SQLite; a use case takes it as `&dyn MilestoneRepo`.
#[async_trait]
pub trait MilestoneRepo: Send + Sync {
    /// The user's milestones, newest first: at most `limit` of them, after skipping
    /// `offset`.
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Milestone>, RepoError>;

    /// The user's milestone with this id; `None` when there is none, or it is another
    /// person's.
    async fn get(&self, user: &UserId, id: MilestoneId) -> Result<Option<Milestone>, RepoError>;

    /// Keeps a new milestone of the user's.
    async fn insert(&self, user: &UserId, milestone: &Milestone) -> Result<(), RepoError>;

    /// Writes the milestone's fields over the stored row; `false` when the user has no
    /// row with its id (nothing is written).
    async fn update(&self, user: &UserId, milestone: &Milestone) -> Result<bool, RepoError>;

    /// Removes the user's milestone with this id; `false` when there was none.
    async fn delete(&self, user: &UserId, id: MilestoneId) -> Result<bool, RepoError>;
}
