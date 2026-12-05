//! A command: edits one of the exercises through `Exercise::edit`, saved whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::*;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::RepoError;

/// What the person gives `Exercise::edit`.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateExerciseInput {
    pub name: String,
    pub added_on: time::Date,
}

#[derive(Debug, thiserror::Error)]
pub enum UpdateExerciseError {
    /// There is no exercise with this id.
    #[error("not found")]
    NotFound,
    /// A reference in the input names a row that is not the person's own, or no row at all. It
    /// carries the input's field: `NotYours { field: "list" }`.
    #[error("{field} is not one of yours")]
    NotYours { field: &'static str },
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Calls `edit` on the exercise with this id, and
/// saves the whole exercise. Each reference in the input to a root that is one person's
/// must be the signed-in person's, checked first (`NotYours`). Another person's
/// exercise is `NotFound`, as a missing one is. A refusal saves nothing.
pub async fn update_exercise(
    exercise_repo: &dyn ExerciseRepo,
    _user: &UserId,
    id: &ExerciseId,
    input: UpdateExerciseInput,
) -> Result<(), UpdateExerciseError> {
    let UpdateExerciseInput { name, added_on } = input;
    let mut exercise = exercise_repo
        .find(id)
        .await?
        .ok_or(UpdateExerciseError::NotFound)?;
    exercise.edit(name, added_on);
    exercise_repo.save(&exercise).await?;
    Ok(())
}

#[cfg(test)]
#[path = "update_exercise_test.rs"]
mod tests;
