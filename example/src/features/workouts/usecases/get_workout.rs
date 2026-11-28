//! Get workout.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::form::FieldErrors;
use crate::shared::repo::RepoError;

/// What the person asks for.
pub struct GetWorkoutInput {
    pub todo_field: (),
}

#[derive(Debug, thiserror::Error)]
pub enum GetWorkoutError {
    /// The input breaks a rule of the domain (a query that cannot be wrong drops this).
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

pub async fn get_workout(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
    input: GetWorkoutInput,
) -> Result<(), GetWorkoutError> {
    todo!("hole handle: its first case, from the test beside it, for this user only")
}

#[cfg(test)]
#[path = "get_workout_test.rs"]
mod tests;
