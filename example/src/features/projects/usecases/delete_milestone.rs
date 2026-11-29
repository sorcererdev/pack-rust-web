//! Removes one of a person's milestones.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::milestone::MilestoneId;
use crate::features::projects::ports::milestone_repo::MilestoneRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteMilestoneError {
    /// The person has no milestone with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Removes `user`'s milestone `id`; another person's id is `NotFound` and removes
/// nothing.
pub async fn delete_milestone(
    milestone_repo: &dyn MilestoneRepo,
    user: &UserId,
    id: MilestoneId,
) -> Result<(), DeleteMilestoneError> {
    if milestone_repo.delete(user, id).await? {
        Ok(())
    } else {
        Err(DeleteMilestoneError::NotFound)
    }
}

#[cfg(test)]
#[path = "delete_milestone_test.rs"]
mod tests;
