//! A command: `move_up` on one of the person's workouts, saved whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::*;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

/// What the person gives `Workout::move_up`.
#[derive(Debug, Clone, PartialEq)]
pub struct MoveUpWorkoutInput {
    pub entry: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum MoveUpWorkoutError {
    /// There is no workout with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    /// A reference in the input names a row that is not the person's own, or no row at all. It
    /// carries the input's field: `NotYours { field: "list" }`.
    #[error("{field} is not one of yours")]
    NotYours { field: &'static str },
    /// The workout refused; nothing was saved.
    #[error("refused: {0:?}")]
    Refused(WorkoutError),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Calls `move_up` on the workout with this id, when it is `user`'s, and
/// saves the whole workout. Each reference in the input to a root that is one person's
/// must be `user`'s, checked first (`NotYours`). Another person's
/// workout is `NotFound`, as a missing one is. A refusal saves nothing.
pub async fn move_up_workout(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
    id: &WorkoutId,
    input: MoveUpWorkoutInput,
) -> Result<(), MoveUpWorkoutError> {
    let MoveUpWorkoutInput { entry } = input;
    let mut workout = workout_repo
        .find(user, id)
        .await?
        .ok_or(MoveUpWorkoutError::NotFound)?;
    workout
        .move_up(entry)
        .map_err(MoveUpWorkoutError::Refused)?;
    workout_repo.save(&workout).await?;
    Ok(())
}

#[cfg(test)]
#[path = "move_up_workout_test.rs"]
mod tests;
