//! A query: one workout of the person's, whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum FindWorkoutError {
    /// There is no workout with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// The workout with this id, when it is `user`'s; another person's is `NotFound`, as a
/// missing one is.
pub async fn find_workout(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
    id: &WorkoutId,
) -> Result<Workout, FindWorkoutError> {
    workout_repo
        .find(user, id)
        .await?
        .ok_or(FindWorkoutError::NotFound)
}

#[cfg(test)]
#[path = "find_workout_test.rs"]
mod tests;
