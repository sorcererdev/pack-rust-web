//! Adds a new exercise to a person's exercises.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseInput;
use crate::features::exercises::domain::exercise::UNIQUE;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum CreateExerciseError {
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// A new exercise of `user`'s from `input`, stored and returned. Each reference must be
/// one of the person's own rows: another person's id gets "Choose one of yours", with every
/// other problem of the input, and nothing is stored. A value of a unique field (`UNIQUE`) that
/// another of the person's exercises has gets "Already taken".
pub async fn create_exercise(
    exercise_repo: &dyn ExerciseRepo,
    clock: &dyn Clock,
    user: &UserId,
    input: ExerciseInput,
) -> Result<Exercise, CreateExerciseError> {
    let errors = FieldErrors::default();
    let exercise = errors
        .combined(Exercise::new(*user, input, clock.now()))
        .map_err(CreateExerciseError::Invalid)?;
    exercise_repo
        .insert(user, &exercise)
        .await
        .map_err(refused)?;
    Ok(exercise)
}

/// The repository's error as this use case's: a unique field's value the person has used
/// already is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> CreateExerciseError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => CreateExerciseError::Invalid(errors),
            None => CreateExerciseError::Repo(RepoError::Conflict(columns)),
        },
        error => CreateExerciseError::Repo(error),
    }
}

#[cfg(test)]
#[path = "create_exercise_test.rs"]
mod tests;
