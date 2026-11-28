//! List exercises.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::RepoError;

/// What the person asks for: their whole catalogue, so nothing yet.
pub struct ListExercisesInput {}

#[derive(Debug, thiserror::Error)]
pub enum ListExercisesError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// The user's exercises, by name.
pub async fn list_exercises(
    exercise_repo: &dyn ExerciseRepo,
    user: &UserId,
    _input: ListExercisesInput,
) -> Result<Vec<Exercise>, ListExercisesError> {
    Ok(exercise_repo.list(user).await?)
}

#[cfg(test)]
#[path = "list_exercises_test.rs"]
mod tests;
