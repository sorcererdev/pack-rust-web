//! A command: removes one exercise, with all its parts.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteExerciseError {
    /// There is no exercise with this id.
    #[error("not found")]
    NotFound,
    /// Other rows still point at it (the database's message): it stays.
    #[error("still in use: {0}")]
    InUse(String),
    #[error(transparent)]
    Repo(RepoError),
}

/// Removes the exercise with this id. While other rows point at it the
/// database refuses, and that is `InUse`.
pub async fn delete_exercise(
    exercise_repo: &dyn ExerciseRepo,
    _user: &UserId,
    id: &ExerciseId,
) -> Result<(), DeleteExerciseError> {
    match exercise_repo.delete(id).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(DeleteExerciseError::NotFound),
        Err(RepoError::InUse(why)) => Err(DeleteExerciseError::InUse(why)),
        Err(error) => Err(DeleteExerciseError::Repo(error)),
    }
}

#[cfg(test)]
#[path = "delete_exercise_test.rs"]
mod tests;
