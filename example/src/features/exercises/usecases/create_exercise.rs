//! Create exercise.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::clock::Clock;
use crate::shared::form::FieldErrors;
use crate::shared::repo::RepoError;

/// What the person asks for.
pub struct CreateExerciseInput {
    pub name: String,
}

#[derive(Debug, thiserror::Error)]
pub enum CreateExerciseError {
    /// The input breaks a rule of the domain (a query that cannot be wrong drops this).
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// A new exercise in the user's catalogue.
pub async fn create_exercise(
    exercise_repo: &dyn ExerciseRepo,
    user: &UserId,
    input: CreateExerciseInput,
    clock: &dyn Clock,
) -> Result<Exercise, CreateExerciseError> {
    let exercise =
        Exercise::new(*user, &input.name, clock.now()).map_err(CreateExerciseError::Invalid)?;
    exercise_repo.insert(user, &exercise).await?;
    Ok(exercise)
}

#[cfg(test)]
#[path = "create_exercise_test.rs"]
mod tests;
