//! Removes one of a person's tasks.

use crate::features::accounts::domain::user::UserId;
use crate::features::tasks::domain::task::TaskId;
use crate::features::tasks::ports::task_repo::TaskRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteTaskError {
    /// The person has no task with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Removes `user`'s task `id`; another person's id is `NotFound` and removes
/// nothing.
pub async fn delete_task(
    task_repo: &dyn TaskRepo,
    user: &UserId,
    id: TaskId,
) -> Result<(), DeleteTaskError> {
    if task_repo.delete(user, id).await? {
        Ok(())
    } else {
        Err(DeleteTaskError::NotFound)
    }
}

#[cfg(test)]
#[path = "delete_task_test.rs"]
mod tests;
