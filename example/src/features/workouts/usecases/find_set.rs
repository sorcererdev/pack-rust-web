//! One of a person's sets, by its id: what editing it starts from.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::set::Set;
use crate::features::workouts::domain::set::SetId;
use crate::features::workouts::ports::set_repo::SetRepo;
use crate::shared::repo::RepoError;

/// `user`'s set `id`; `None` when there is none, or it is another person's.
pub async fn find_set(
    set_repo: &dyn SetRepo,
    user: &UserId,
    id: SetId,
) -> Result<Option<Set>, RepoError> {
    set_repo.get(user, id).await
}

#[cfg(test)]
#[path = "find_set_test.rs"]
mod tests;
