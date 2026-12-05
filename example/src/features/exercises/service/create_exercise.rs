//! A command: makes a new exercise.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::*;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::RepoError;

/// What the person gives to make a exercise: what `Exercise::new` takes.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateExerciseInput {
    pub name: String,
    pub added_on: time::Date,
}

#[derive(Debug, thiserror::Error)]
pub enum CreateExerciseError {
    /// A reference in the input names a row that is not the person's own, or no row at all. It
    /// carries the input's field: `NotYours { field: "list" }`.
    #[error("{field} is not one of yours")]
    NotYours { field: &'static str },
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Makes a exercise from `input`, saves it and gives its id. Each
/// reference to a root that is one person's must be the signed-in person's, checked before anything else:
/// another person's id, or a missing one, is `NotYours` and nothing is saved.
pub async fn create_exercise(
    exercise_repo: &dyn ExerciseRepo,
    _user: &UserId,
    input: CreateExerciseInput,
) -> Result<ExerciseId, CreateExerciseError> {
    let CreateExerciseInput { name, added_on } = input;
    let exercise = Exercise::new(name, added_on);
    exercise_repo.save(&exercise).await?;
    Ok(exercise.id)
}

#[cfg(test)]
#[path = "create_exercise_test.rs"]
mod tests;
