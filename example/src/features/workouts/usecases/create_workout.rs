//! Adds a new workout to a person's workouts.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::UNIQUE;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutInput;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum CreateWorkoutError {
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// A new workout of `user`'s from `input`, stored and returned. Each reference must be
/// one of the person's own rows: another person's id gets "Choose one of yours", with every
/// other problem of the input, and nothing is stored. A value of a unique field (`UNIQUE`) that
/// another of the person's workouts has gets "Already taken".
pub async fn create_workout(
    workout_repo: &dyn WorkoutRepo,
    clock: &dyn Clock,
    user: &UserId,
    input: WorkoutInput,
) -> Result<Workout, CreateWorkoutError> {
    let errors = FieldErrors::default();
    let workout = errors
        .combined(Workout::new(*user, input, clock.now()))
        .map_err(CreateWorkoutError::Invalid)?;
    workout_repo.insert(user, &workout).await.map_err(refused)?;
    Ok(workout)
}

/// The repository's error as this use case's: a unique field's value the person has used
/// already is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> CreateWorkoutError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => CreateWorkoutError::Invalid(errors),
            None => CreateWorkoutError::Repo(RepoError::Conflict(columns)),
        },
        error => CreateWorkoutError::Repo(error),
    }
}

#[cfg(test)]
#[path = "create_workout_test.rs"]
mod tests;
