//! Adds a new task to a person's tasks.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::features::tasks::domain::task::Task;
use crate::features::tasks::domain::task::TaskInput;
use crate::features::tasks::domain::task::UNIQUE;
use crate::features::tasks::ports::task_repo::TaskRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum CreateTaskError {
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// A new task of `user`'s from `input`, stored and returned. Each reference must be
/// one of the person's own rows: another person's id gets "Choose one of yours", with every
/// other problem of the input, and nothing is stored. A value of a unique field (`UNIQUE`) that
/// another of the person's tasks has gets "Already taken".
pub async fn create_task(
    task_repo: &dyn TaskRepo,
    project_repo: &dyn ProjectRepo,
    clock: &dyn Clock,
    user: &UserId,
    input: TaskInput,
) -> Result<Task, CreateTaskError> {
    let errors = FieldErrors::default();
    let not_yours = project_repo.get(user, input.project_id).await?.is_none();
    let errors = errors.with_when(not_yours, "project_id", crate::shared::form::NOT_YOURS);
    let task = errors
        .combined(Task::new(*user, input, clock.now()))
        .map_err(CreateTaskError::Invalid)?;
    task_repo.insert(user, &task).await.map_err(refused)?;
    Ok(task)
}

/// The repository's error as this use case's: a unique field's value the person has used
/// already is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> CreateTaskError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => CreateTaskError::Invalid(errors),
            None => CreateTaskError::Repo(RepoError::Conflict(columns)),
        },
        error => CreateTaskError::Repo(error),
    }
}

#[cfg(test)]
#[path = "create_task_test.rs"]
mod tests;
