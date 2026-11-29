//! One of a person's milestones, by its id: what editing it starts from.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::milestone::Milestone;
use crate::features::projects::domain::milestone::MilestoneId;
use crate::features::projects::ports::milestone_repo::MilestoneRepo;
use crate::shared::repo::RepoError;

/// `user`'s milestone `id`; `None` when there is none, or it is another person's.
pub async fn find_milestone(
    milestone_repo: &dyn MilestoneRepo,
    user: &UserId,
    id: MilestoneId,
) -> Result<Option<Milestone>, RepoError> {
    milestone_repo.get(user, id).await
}

#[cfg(test)]
#[path = "find_milestone_test.rs"]
mod tests;
