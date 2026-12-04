//! A command: removes one workout of the person's, with all its parts.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteWorkoutError {
    /// There is no workout with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    /// Other rows still point at it (the database's message): it stays.
    #[error("still in use: {0}")]
    InUse(String),
    #[error(transparent)]
    Repo(RepoError),
}

/// Removes the workout with this id, when it is `user`'s; another person's is
/// `NotFound`, as a missing one is, and stays as it was. While other rows point at it the
/// database refuses, and that is `InUse`.
pub async fn delete_workout(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
    id: &WorkoutId,
) -> Result<(), DeleteWorkoutError> {
    match workout_repo.delete(user, id).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(DeleteWorkoutError::NotFound),
        Err(RepoError::InUse(why)) => Err(DeleteWorkoutError::InUse(why)),
        Err(error) => Err(DeleteWorkoutError::Repo(error)),
    }
}

#[cfg(test)]
#[path = "delete_workout_test.rs"]
mod tests;
