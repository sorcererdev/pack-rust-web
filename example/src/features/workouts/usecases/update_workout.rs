//! Changes one of a person's workouts.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::domain::workout::WorkoutInput;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::clock::Clock;
use crate::shared::form::FieldErrors;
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
/// person's own rows, as when it was made.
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
    if workout_repo.update(user, &updated).await? {
        Ok(updated)
    } else {
        Err(UpdateWorkoutError::NotFound)
    }
}

#[cfg(test)]
#[path = "update_workout_test.rs"]
mod tests;
