//! A query: one exercise, whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum FindExerciseError {
    /// There is no exercise with this id.
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// The exercise with this id.
pub async fn find_exercise(
    exercise_repo: &dyn ExerciseRepo,
    _user: &UserId,
    id: &ExerciseId,
) -> Result<Exercise, FindExerciseError> {
    exercise_repo
        .find(id)
        .await?
        .ok_or(FindExerciseError::NotFound)
}

#[cfg(test)]
#[path = "find_exercise_test.rs"]
mod tests;
