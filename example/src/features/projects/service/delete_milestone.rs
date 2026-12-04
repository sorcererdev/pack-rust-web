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
    /// Other rows still point at it (rows of a table that does not delete with it), so it stays.
    #[error("still in use")]
    InUse,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Removes `user`'s milestone `id`; another person's id is `NotFound` and removes
/// nothing, and one that other rows still point at is `InUse` and stays.
///
/// Example: a milestone that a row of another table names (with no `ON DELETE CASCADE`)
/// gives `InUse`; the rows `crud` made for it go with it.
pub async fn delete_milestone(
    milestone_repo: &dyn MilestoneRepo,
    user: &UserId,
    id: MilestoneId,
) -> Result<(), DeleteMilestoneError> {
    match milestone_repo.delete(user, id).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(DeleteMilestoneError::NotFound),
        Err(RepoError::InUse(_)) => Err(DeleteMilestoneError::InUse),
        Err(error) => Err(DeleteMilestoneError::Repo(error)),
    }
}

#[cfg(test)]
#[path = "delete_milestone_test.rs"]
mod tests;
