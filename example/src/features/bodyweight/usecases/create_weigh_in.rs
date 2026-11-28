//! Adds a new weigh in to a person's bodyweight.

use crate::features::accounts::domain::user::UserId;
use crate::features::bodyweight::domain::weigh_in::WeighIn;
use crate::features::bodyweight::domain::weigh_in::WeighInInput;
use crate::features::bodyweight::ports::weigh_in_repo::WeighInRepo;
use crate::shared::clock::Clock;
use crate::shared::form::FieldErrors;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum CreateWeighInError {
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// A new weigh in of `user`'s from `input`, stored and returned. Each reference must be
/// one of the person's own rows: another person's id gets "Choose one of yours", with every
/// other problem of the input, and nothing is stored.
pub async fn create_weigh_in(
    weigh_in_repo: &dyn WeighInRepo,
    clock: &dyn Clock,
    user: &UserId,
    input: WeighInInput,
) -> Result<WeighIn, CreateWeighInError> {
    let errors = FieldErrors::default();
    let weigh_in = errors
        .combined(WeighIn::new(*user, input, clock.now()))
        .map_err(CreateWeighInError::Invalid)?;
    weigh_in_repo.insert(user, &weigh_in).await?;
    Ok(weigh_in)
}

#[cfg(test)]
#[path = "create_weigh_in_test.rs"]
mod tests;
