//! Adds a new project to a person's projects.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::project::Project;
use crate::features::projects::domain::project::ProjectInput;
use crate::features::projects::domain::project::UNIQUE;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum CreateProjectError {
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// A new project of `user`'s from `input`, stored and returned. Each reference must be
/// one of the person's own rows: another person's id gets "Choose one of yours", with every
/// other problem of the input, and nothing is stored. A value of a unique field (`UNIQUE`) that
/// another of the person's projects has gets "Already taken".
pub async fn create_project(
    project_repo: &dyn ProjectRepo,
    clock: &dyn Clock,
    user: &UserId,
    input: ProjectInput,
) -> Result<Project, CreateProjectError> {
    let errors = FieldErrors::default();
    let project = errors
        .combined(Project::new(*user, input, clock.now()))
        .map_err(CreateProjectError::Invalid)?;
    project_repo.insert(user, &project).await.map_err(refused)?;
    Ok(project)
}

/// The repository's error as this use case's: a unique field's value the person has used
/// already is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> CreateProjectError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => CreateProjectError::Invalid(errors),
            None => CreateProjectError::Repo(RepoError::Conflict(columns)),
        },
        error => CreateProjectError::Repo(error),
    }
}

#[cfg(test)]
#[path = "create_project_test.rs"]
mod tests;
