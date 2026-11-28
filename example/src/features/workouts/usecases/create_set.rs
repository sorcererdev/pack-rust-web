//! Adds a new set to a person's sets.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::features::workouts::domain::set::Set;
use crate::features::workouts::domain::set::SetInput;
use crate::features::workouts::domain::set::UNIQUE;
use crate::features::workouts::ports::set_repo::SetRepo;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum CreateSetError {
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// A new set of `user`'s from `input`, stored and returned. Each reference must be
/// one of the person's own rows: another person's id gets "Choose one of yours", with every
/// other problem of the input, and nothing is stored. A value of a unique field (`UNIQUE`) that
/// another of the person's sets has gets "Already taken".
pub async fn create_set(
    set_repo: &dyn SetRepo,
    workout_repo: &dyn WorkoutRepo,
    exercise_repo: &dyn ExerciseRepo,
    clock: &dyn Clock,
    user: &UserId,
    input: SetInput,
) -> Result<Set, CreateSetError> {
    let errors = FieldErrors::default();
    let not_yours = workout_repo.get(user, input.workout_id).await?.is_none();
    let errors = errors.with_when(not_yours, "workout_id", crate::shared::form::NOT_YOURS);
    let not_yours = exercise_repo.get(user, input.exercise_id).await?.is_none();
    let errors = errors.with_when(not_yours, "exercise_id", crate::shared::form::NOT_YOURS);
    let set = errors
        .combined(Set::new(*user, input, clock.now()))
        .map_err(CreateSetError::Invalid)?;
    set_repo.insert(user, &set).await.map_err(refused)?;
    Ok(set)
}

/// The repository's error as this use case's: a unique field's value the person has used
/// already is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> CreateSetError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => CreateSetError::Invalid(errors),
            None => CreateSetError::Repo(RepoError::Conflict(columns)),
        },
        error => CreateSetError::Repo(error),
    }
}

#[cfg(test)]
#[path = "create_set_test.rs"]
mod tests;
