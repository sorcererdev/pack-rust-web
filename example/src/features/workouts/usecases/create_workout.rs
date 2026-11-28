//! Adds a new workout to a person's workouts.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutInput;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::clock::Clock;
use crate::shared::form::FieldErrors;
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
/// other problem of the input, and nothing is stored.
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
    workout_repo.insert(user, &workout).await?;
    Ok(workout)
}

#[cfg(test)]
#[path = "create_workout_test.rs"]
mod tests;
