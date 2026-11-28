//! Changes one of a person's bodyweight.

use crate::features::accounts::domain::user::UserId;
use crate::features::bodyweight::domain::weigh_in::UNIQUE;
use crate::features::bodyweight::domain::weigh_in::WeighIn;
use crate::features::bodyweight::domain::weigh_in::WeighInId;
use crate::features::bodyweight::domain::weigh_in::WeighInInput;
use crate::features::bodyweight::ports::weigh_in_repo::WeighInRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum UpdateWeighInError {
    /// The person has no weigh in with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// `user`'s weigh in `id` with `input`'s values, stored and returned. Another person's
/// id is `NotFound`, before anything else is looked at; each reference must be one of the
/// person's own rows, and each unique field's value free, as when it was made.
pub async fn update_weigh_in(
    weigh_in_repo: &dyn WeighInRepo,
    clock: &dyn Clock,
    user: &UserId,
    id: WeighInId,
    input: WeighInInput,
) -> Result<WeighIn, UpdateWeighInError> {
    let current = weigh_in_repo
        .get(user, id)
        .await?
        .ok_or(UpdateWeighInError::NotFound)?;
    let errors = FieldErrors::default();
    let updated = errors
        .combined(current.update(input, clock.now()))
        .map_err(UpdateWeighInError::Invalid)?;
    if weigh_in_repo
        .update(user, &updated)
        .await
        .map_err(refused)?
    {
        Ok(updated)
    } else {
        Err(UpdateWeighInError::NotFound)
    }
}

/// The repository's error as this use case's: a unique field's value another of the person's
/// bodyweight has is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> UpdateWeighInError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => UpdateWeighInError::Invalid(errors),
            None => UpdateWeighInError::Repo(RepoError::Conflict(columns)),
        },
        error => UpdateWeighInError::Repo(error),
    }
}

#[cfg(test)]
#[path = "update_weigh_in_test.rs"]
mod tests;
