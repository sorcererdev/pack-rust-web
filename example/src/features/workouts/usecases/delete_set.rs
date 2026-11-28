//! Removes one of a person's sets.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::set::SetId;
use crate::features::workouts::ports::set_repo::SetRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteSetError {
    /// The person has no set with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Removes `user`'s set `id`; another person's id is `NotFound` and removes
/// nothing.
pub async fn delete_set(
    set_repo: &dyn SetRepo,
    user: &UserId,
    id: SetId,
) -> Result<(), DeleteSetError> {
    if set_repo.delete(user, id).await? {
        Ok(())
    } else {
        Err(DeleteSetError::NotFound)
    }
}

#[cfg(test)]
#[path = "delete_set_test.rs"]
mod tests;
