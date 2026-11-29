//! One of a person's projects, by its id: what editing it starts from.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::project::Project;
use crate::features::projects::domain::project::ProjectId;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::shared::repo::RepoError;

/// `user`'s project `id`; `None` when there is none, or it is another person's.
pub async fn find_project(
    project_repo: &dyn ProjectRepo,
    user: &UserId,
    id: ProjectId,
) -> Result<Option<Project>, RepoError> {
    project_repo.get(user, id).await
}

#[cfg(test)]
#[path = "find_project_test.rs"]
mod tests;
