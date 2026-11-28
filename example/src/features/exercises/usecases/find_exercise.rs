//! One of a person's exercises, by its id: what editing it starts from.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::RepoError;

/// `user`'s exercise `id`; `None` when there is none, or it is another person's.
pub async fn find_exercise(
    exercise_repo: &dyn ExerciseRepo,
    user: &UserId,
    id: ExerciseId,
) -> Result<Option<Exercise>, RepoError> {
    exercise_repo.get(user, id).await
}

#[cfg(test)]
#[path = "find_exercise_test.rs"]
mod tests;
