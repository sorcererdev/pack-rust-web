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
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Removes `user`'s project `id`; another person's id is `NotFound` and removes
/// nothing.
pub async fn delete_project(
    project_repo: &dyn ProjectRepo,
    user: &UserId,
    id: ProjectId,
) -> Result<(), DeleteProjectError> {
    if project_repo.delete(user, id).await? {
        Ok(())
    } else {
        Err(DeleteProjectError::NotFound)
    }
}

#[cfg(test)]
#[path = "delete_project_test.rs"]
mod tests;
