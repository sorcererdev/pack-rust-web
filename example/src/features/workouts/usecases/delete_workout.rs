//! Removes one of a person's workouts.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteWorkoutError {
    /// The person has no workout with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Removes `user`'s workout `id`; another person's id is `NotFound` and removes
/// nothing.
pub async fn delete_workout(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
    id: WorkoutId,
) -> Result<(), DeleteWorkoutError> {
    if workout_repo.delete(user, id).await? {
        Ok(())
    } else {
        Err(DeleteWorkoutError::NotFound)
    }
}

#[cfg(test)]
#[path = "delete_workout_test.rs"]
mod tests;
