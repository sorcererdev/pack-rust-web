//! One of a person's workouts, for its page.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::{Workout, WorkoutId};
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

/// What the person asks for.
pub struct GetWorkoutInput {
    pub id: WorkoutId,
}

#[derive(Debug, thiserror::Error)]
pub enum GetWorkoutError {
    /// The person has no workout with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// The workout `input.id` of `user`'s; another person's is `NotFound`.
pub async fn get_workout(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
    input: GetWorkoutInput,
) -> Result<Workout, GetWorkoutError> {
    workout_repo
        .get(user, input.id)
        .await?
        .ok_or(GetWorkoutError::NotFound)
}

#[cfg(test)]
#[path = "get_workout_test.rs"]
mod tests;
