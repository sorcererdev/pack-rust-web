//! Changes one of a person's workouts.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::UNIQUE;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::domain::workout::WorkoutInput;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum UpdateWorkoutError {
    /// The person has no workout with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// `user`'s workout `id` with `input`'s values, stored and returned. Another person's
/// id is `NotFound`, before anything else is looked at; each reference must be one of the
/// person's own rows, and each unique field's value free, as when it was made.
pub async fn update_workout(
    workout_repo: &dyn WorkoutRepo,
    clock: &dyn Clock,
    user: &UserId,
    id: WorkoutId,
    input: WorkoutInput,
) -> Result<Workout, UpdateWorkoutError> {
    let current = workout_repo
        .get(user, id)
        .await?
        .ok_or(UpdateWorkoutError::NotFound)?;
    let errors = FieldErrors::default();
    let updated = errors
        .combined(current.update(input, clock.now()))
        .map_err(UpdateWorkoutError::Invalid)?;
    if workout_repo.update(user, &updated).await.map_err(refused)? {
        Ok(updated)
    } else {
        Err(UpdateWorkoutError::NotFound)
    }
}

/// The repository's error as this use case's: a unique field's value another of the person's
/// workouts has is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> UpdateWorkoutError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => UpdateWorkoutError::Invalid(errors),
            None => UpdateWorkoutError::Repo(RepoError::Conflict(columns)),
        },
        error => UpdateWorkoutError::Repo(error),
    }
}

#[cfg(test)]
#[path = "update_workout_test.rs"]
mod tests;
