//! Removes one of a person's exercises.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteExerciseError {
    /// The person has no exercise with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Removes `user`'s exercise `id`; another person's id is `NotFound` and removes
/// nothing.
pub async fn delete_exercise(
    exercise_repo: &dyn ExerciseRepo,
    user: &UserId,
    id: ExerciseId,
) -> Result<(), DeleteExerciseError> {
    if exercise_repo.delete(user, id).await? {
        Ok(())
    } else {
        Err(DeleteExerciseError::NotFound)
    }
}

#[cfg(test)]
#[path = "delete_exercise_test.rs"]
mod tests;
