//! A command: makes a new workout for the person who asks.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::*;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

/// What the person gives to make a workout: what `Workout::new` takes,
/// but the owner.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateWorkoutInput {
    pub performed_on: time::Date,
}

#[derive(Debug, thiserror::Error)]
pub enum CreateWorkoutError {
    /// A reference in the input names a row that is not the person's own, or no row at all. It
    /// carries the input's field: `NotYours { field: "list" }`.
    #[error("{field} is not one of yours")]
    NotYours { field: &'static str },
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Makes a workout from `input` for `user`, saves it and gives its id. Each
/// reference to a root that is one person's must be `user`'s, checked before anything else:
/// another person's id, or a missing one, is `NotYours` and nothing is saved.
pub async fn create_workout(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
    input: CreateWorkoutInput,
) -> Result<WorkoutId, CreateWorkoutError> {
    let CreateWorkoutInput { performed_on } = input;
    let workout = Workout::new(*user, performed_on);
    workout_repo.save(&workout).await?;
    Ok(workout.id)
}

#[cfg(test)]
#[path = "create_workout_test.rs"]
mod tests;
