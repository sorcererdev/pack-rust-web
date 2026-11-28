//! Changes one of a person's sets.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::features::workouts::domain::set::Set;
use crate::features::workouts::domain::set::SetId;
use crate::features::workouts::domain::set::SetInput;
use crate::features::workouts::domain::set::UNIQUE;
use crate::features::workouts::ports::set_repo::SetRepo;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum UpdateSetError {
    /// The person has no set with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// `user`'s set `id` with `input`'s values, stored and returned. Another person's
/// id is `NotFound`, before anything else is looked at; each reference must be one of the
/// person's own rows, and each unique field's value free, as when it was made.
pub async fn update_set(
    set_repo: &dyn SetRepo,
    workout_repo: &dyn WorkoutRepo,
    exercise_repo: &dyn ExerciseRepo,
    clock: &dyn Clock,
    user: &UserId,
    id: SetId,
    input: SetInput,
) -> Result<Set, UpdateSetError> {
    let current = set_repo
        .get(user, id)
        .await?
        .ok_or(UpdateSetError::NotFound)?;
    let errors = FieldErrors::default();
    let not_yours = workout_repo.get(user, input.workout_id).await?.is_none();
    let errors = errors.with_when(not_yours, "workout_id", crate::shared::form::NOT_YOURS);
    let not_yours = exercise_repo.get(user, input.exercise_id).await?.is_none();
    let errors = errors.with_when(not_yours, "exercise_id", crate::shared::form::NOT_YOURS);
    let updated = errors
        .combined(current.update(input, clock.now()))
        .map_err(UpdateSetError::Invalid)?;
    if set_repo.update(user, &updated).await.map_err(refused)? {
        Ok(updated)
    } else {
        Err(UpdateSetError::NotFound)
    }
}

/// The repository's error as this use case's: a unique field's value another of the person's
/// sets has is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> UpdateSetError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => UpdateSetError::Invalid(errors),
            None => UpdateSetError::Repo(RepoError::Conflict(columns)),
        },
        error => UpdateSetError::Repo(error),
    }
}

#[cfg(test)]
#[path = "update_set_test.rs"]
mod tests;
