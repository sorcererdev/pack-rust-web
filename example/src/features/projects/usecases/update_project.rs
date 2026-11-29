//! Changes one of a person's projects.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::project::Project;
use crate::features::projects::domain::project::ProjectId;
use crate::features::projects::domain::project::ProjectInput;
use crate::features::projects::domain::project::UNIQUE;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum UpdateProjectError {
    /// The person has no project with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// `user`'s project `id` with `input`'s values, stored and returned. Another person's
/// id is `NotFound`, before anything else is looked at; each reference must be one of the
/// person's own rows, and each unique field's value free, as when it was made.
pub async fn update_project(
    project_repo: &dyn ProjectRepo,
    clock: &dyn Clock,
    user: &UserId,
    id: ProjectId,
    input: ProjectInput,
) -> Result<Project, UpdateProjectError> {
    let current = project_repo
        .get(user, id)
        .await?
        .ok_or(UpdateProjectError::NotFound)?;
    let errors = FieldErrors::default();
    let updated = errors
        .combined(current.update(input, clock.now()))
        .map_err(UpdateProjectError::Invalid)?;
    if project_repo.update(user, &updated).await.map_err(refused)? {
        Ok(updated)
    } else {
        Err(UpdateProjectError::NotFound)
    }
}

/// The repository's error as this use case's: a unique field's value another of the person's
/// projects has is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> UpdateProjectError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => UpdateProjectError::Invalid(errors),
            None => UpdateProjectError::Repo(RepoError::Conflict(columns)),
        },
        error => UpdateProjectError::Repo(error),
    }
}

#[cfg(test)]
#[path = "update_project_test.rs"]
mod tests;
