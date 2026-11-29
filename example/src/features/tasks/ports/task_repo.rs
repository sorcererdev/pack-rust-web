//! Where a person's tasks are kept.

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::tasks::domain::task::Task;
use crate::features::tasks::domain::task::TaskId;
use crate::shared::repo::RepoError;

/// A person's tasks: every method reads or writes the rows of one user only.
/// `SqliteTaskRepo` keeps them in SQLite; a use case takes it as `&dyn TaskRepo`.
#[async_trait]
pub trait TaskRepo: Send + Sync {
    /// The user's tasks, newest first: at most `limit` of them, after skipping
    /// `offset`.
    async fn list(&self, user: &UserId, limit: u32, offset: u32) -> Result<Vec<Task>, RepoError>;

    /// The user's task with this id; `None` when there is none, or it is another
    /// person's.
    async fn get(&self, user: &UserId, id: TaskId) -> Result<Option<Task>, RepoError>;

    /// Keeps a new task of the user's.
    async fn insert(&self, user: &UserId, task: &Task) -> Result<(), RepoError>;

    /// Writes the task's fields over the stored row; `false` when the user has no
    /// row with its id (nothing is written).
    async fn update(&self, user: &UserId, task: &Task) -> Result<bool, RepoError>;

    /// Removes the user's task with this id; `false` when there was none.
    async fn delete(&self, user: &UserId, id: TaskId) -> Result<bool, RepoError>;
}
