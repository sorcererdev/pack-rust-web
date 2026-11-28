//! Changes one of a person's exercises.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::exercises::domain::exercise::ExerciseInput;
use crate::features::exercises::domain::exercise::UNIQUE;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum UpdateExerciseError {
    /// The person has no exercise with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// `user`'s exercise `id` with `input`'s values, stored and returned. Another person's
/// id is `NotFound`, before anything else is looked at; each reference must be one of the
/// person's own rows, and each unique field's value free, as when it was made.
pub async fn update_exercise(
    exercise_repo: &dyn ExerciseRepo,
    clock: &dyn Clock,
    user: &UserId,
    id: ExerciseId,
    input: ExerciseInput,
) -> Result<Exercise, UpdateExerciseError> {
    let current = exercise_repo
        .get(user, id)
        .await?
        .ok_or(UpdateExerciseError::NotFound)?;
    let errors = FieldErrors::default();
    let updated = errors
        .combined(current.update(input, clock.now()))
        .map_err(UpdateExerciseError::Invalid)?;
    if exercise_repo
        .update(user, &updated)
        .await
        .map_err(refused)?
    {
        Ok(updated)
    } else {
        Err(UpdateExerciseError::NotFound)
    }
}

/// The repository's error as this use case's: a unique field's value another of the person's
/// exercises has is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> UpdateExerciseError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => UpdateExerciseError::Invalid(errors),
            None => UpdateExerciseError::Repo(RepoError::Conflict(columns)),
        },
        error => UpdateExerciseError::Repo(error),
    }
}

#[cfg(test)]
#[path = "update_exercise_test.rs"]
mod tests;
