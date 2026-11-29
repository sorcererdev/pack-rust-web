//! Changes one of a person's tasks.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::features::tasks::domain::task::Task;
use crate::features::tasks::domain::task::TaskId;
use crate::features::tasks::domain::task::TaskInput;
use crate::features::tasks::domain::task::UNIQUE;
use crate::features::tasks::ports::task_repo::TaskRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum UpdateTaskError {
    /// The person has no task with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// `user`'s task `id` with `input`'s values, stored and returned. Another person's
/// id is `NotFound`, before anything else is looked at; each reference must be one of the
/// person's own rows, and each unique field's value free, as when it was made.
pub async fn update_task(
    task_repo: &dyn TaskRepo,
    project_repo: &dyn ProjectRepo,
    clock: &dyn Clock,
    user: &UserId,
    id: TaskId,
    input: TaskInput,
) -> Result<Task, UpdateTaskError> {
    let current = task_repo
        .get(user, id)
        .await?
        .ok_or(UpdateTaskError::NotFound)?;
    let errors = FieldErrors::default();
    let not_yours = project_repo.get(user, input.project_id).await?.is_none();
    let errors = errors.with_when(not_yours, "project_id", crate::shared::form::NOT_YOURS);
    let updated = errors
        .combined(current.update(input, clock.now()))
        .map_err(UpdateTaskError::Invalid)?;
    if task_repo.update(user, &updated).await.map_err(refused)? {
        Ok(updated)
    } else {
        Err(UpdateTaskError::NotFound)
    }
}

/// The repository's error as this use case's: a unique field's value another of the person's
/// tasks has is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> UpdateTaskError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => UpdateTaskError::Invalid(errors),
            None => UpdateTaskError::Repo(RepoError::Conflict(columns)),
        },
        error => UpdateTaskError::Repo(error),
    }
}

#[cfg(test)]
#[path = "update_task_test.rs"]
mod tests;
