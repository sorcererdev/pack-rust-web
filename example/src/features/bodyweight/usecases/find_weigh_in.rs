//! One of a person's bodyweight, by its id: what editing it starts from.

use crate::features::accounts::domain::user::UserId;
use crate::features::bodyweight::domain::weigh_in::WeighIn;
use crate::features::bodyweight::domain::weigh_in::WeighInId;
use crate::features::bodyweight::ports::weigh_in_repo::WeighInRepo;
use crate::shared::repo::RepoError;

/// `user`'s weigh in `id`; `None` when there is none, or it is another person's.
pub async fn find_weigh_in(
    weigh_in_repo: &dyn WeighInRepo,
    user: &UserId,
    id: WeighInId,
) -> Result<Option<WeighIn>, RepoError> {
    weigh_in_repo.get(user, id).await
}

#[cfg(test)]
#[path = "find_weigh_in_test.rs"]
mod tests;
