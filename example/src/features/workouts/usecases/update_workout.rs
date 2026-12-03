//! A command: edits one of the person's workouts through `Workout::edit`, saved whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::*;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

/// What the person gives `Workout::edit`.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateWorkoutInput {
    pub performed_on: time::Date,
}

#[derive(Debug, thiserror::Error)]
pub enum UpdateWorkoutError {
    /// There is no workout with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    /// A reference in the input names a row that is not the person's own, or no row at all. It
    /// carries the input's field: `NotYours { field: "list" }`.
    #[error("{field} is not one of yours")]
    NotYours { field: &'static str },
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Calls `edit` on the workout with this id, when it is `user`'s, and
/// saves the whole workout. Each reference in the input to a root that is one person's
/// must be `user`'s, checked first (`NotYours`). Another person's
/// workout is `NotFound`, as a missing one is. A refusal saves nothing.
pub async fn update_workout(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
    id: &WorkoutId,
    input: UpdateWorkoutInput,
) -> Result<(), UpdateWorkoutError> {
    let UpdateWorkoutInput { performed_on } = input;
    let mut workout = workout_repo
        .find(user, id)
        .await?
        .ok_or(UpdateWorkoutError::NotFound)?;
    workout.edit(performed_on);
    workout_repo.save(&workout).await?;
    Ok(())
}

#[cfg(test)]
#[path = "update_workout_test.rs"]
mod tests;
