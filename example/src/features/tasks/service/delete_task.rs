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
    /// Other rows still point at it (rows of a table that does not delete with it), so it stays.
    #[error("still in use")]
    InUse,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Removes `user`'s task `id`; another person's id is `NotFound` and removes
/// nothing, and one that other rows still point at is `InUse` and stays.
///
/// Example: a task that a row of another table names (with no `ON DELETE CASCADE`)
/// gives `InUse`; the rows `crud` made for it go with it.
pub async fn delete_task(
    task_repo: &dyn TaskRepo,
    user: &UserId,
    id: TaskId,
) -> Result<(), DeleteTaskError> {
    match task_repo.delete(user, id).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(DeleteTaskError::NotFound),
        Err(RepoError::InUse(_)) => Err(DeleteTaskError::InUse),
        Err(error) => Err(DeleteTaskError::Repo(error)),
    }
}

#[cfg(test)]
#[path = "delete_task_test.rs"]
mod tests;
