//! Weight series.

use crate::features::accounts::domain::user::UserId;
use crate::features::bodyweight::ports::weigh_in_repo::WeighInRepo;
use crate::shared::form::FieldErrors;
use crate::shared::repo::RepoError;

/// What the person asks for.
pub struct WeightSeriesInput {
    pub todo_field: (),
}

#[derive(Debug, thiserror::Error)]
pub enum WeightSeriesError {
    /// The input breaks a rule of the domain (a query that cannot be wrong drops this).
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

pub async fn weight_series(
    weigh_in_repo: &dyn WeighInRepo,
    user: &UserId,
    input: WeightSeriesInput,
) -> Result<(), WeightSeriesError> {
    todo!("hole handle: its first case, from the test beside it, for this user only")
}

#[cfg(test)]
#[path = "weight_series_test.rs"]
mod tests;
