//! Removes one of a person's bodyweight.

use crate::features::accounts::domain::user::UserId;
use crate::features::bodyweight::domain::weigh_in::WeighInId;
use crate::features::bodyweight::ports::weigh_in_repo::WeighInRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteWeighInError {
    /// The person has no weigh in with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Removes `user`'s weigh in `id`; another person's id is `NotFound` and removes
/// nothing.
pub async fn delete_weigh_in(
    weigh_in_repo: &dyn WeighInRepo,
    user: &UserId,
    id: WeighInId,
) -> Result<(), DeleteWeighInError> {
    if weigh_in_repo.delete(user, id).await? {
        Ok(())
    } else {
        Err(DeleteWeighInError::NotFound)
    }
}

#[cfg(test)]
#[path = "delete_weigh_in_test.rs"]
mod tests;
