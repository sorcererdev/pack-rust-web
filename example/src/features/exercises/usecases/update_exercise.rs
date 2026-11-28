//! Changes one of a person's exercises.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::exercises::domain::exercise::ExerciseInput;
use crate::features::exercises::domain::exercise::NAME_TAKEN;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::clock::Clock;
use crate::shared::form::FieldErrors;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum UpdateExerciseError {
    /// The person has no exercise with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// `user`'s exercise `id` with `input`'s values, stored and returned. Another person's
/// id is `NotFound`, before anything else is looked at; each reference must be one of the
/// person's own rows, as when it was made.
pub async fn update_exercise(
    exercise_repo: &dyn ExerciseRepo,
    clock: &dyn Clock,
    user: &UserId,
    id: ExerciseId,
    input: ExerciseInput,
) -> Result<Exercise, UpdateExerciseError> {
    let current = exercise_repo
        .get(user, id)
        .await?
        .ok_or(UpdateExerciseError::NotFound)?;
    let errors = FieldErrors::default();
    let updated = errors
        .combined(current.update(input, clock.now()))
        .map_err(UpdateExerciseError::Invalid)?;
    match exercise_repo.update(user, &updated).await {
        Ok(true) => Ok(updated),
        Ok(false) => Err(UpdateExerciseError::NotFound),
        Err(RepoError::Conflict) => Err(UpdateExerciseError::Invalid(
            FieldErrors::default().with("name", NAME_TAKEN),
        )),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
#[path = "update_exercise_test.rs"]
mod tests;
