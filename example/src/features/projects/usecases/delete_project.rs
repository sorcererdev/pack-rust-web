//! Removes one of a person's projects.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::project::ProjectId;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteProjectError {
    /// The person has no project with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    /// Other rows still point at it (rows of a table that does not delete with it), so it stays.
    #[error("still in use")]
    InUse,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Removes `user`'s project `id`; another person's id is `NotFound` and removes
/// nothing, and one that other rows still point at is `InUse` and stays.
///
/// Example: a project that a row of another table names (with no `ON DELETE CASCADE`)
/// gives `InUse`; the rows `crud` made for it go with it.
pub async fn delete_project(
    project_repo: &dyn ProjectRepo,
    user: &UserId,
    id: ProjectId,
) -> Result<(), DeleteProjectError> {
    match project_repo.delete(user, id).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(DeleteProjectError::NotFound),
        Err(RepoError::InUse(_)) => Err(DeleteProjectError::InUse),
        Err(error) => Err(DeleteProjectError::Repo(error)),
    }
}

#[cfg(test)]
#[path = "delete_project_test.rs"]
mod tests;
