//! Changes one of a person's milestones.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::milestone::Milestone;
use crate::features::projects::domain::milestone::MilestoneId;
use crate::features::projects::domain::milestone::MilestoneInput;
use crate::features::projects::domain::milestone::UNIQUE;
use crate::features::projects::ports::milestone_repo::MilestoneRepo;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum UpdateMilestoneError {
    /// The person has no milestone with this id (it may be another person's).
    #[error("not found")]
    NotFound,
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// `user`'s milestone `id` with `input`'s values, stored and returned. Another person's
/// id is `NotFound`, before anything else is looked at; each reference must be one of the
/// person's own rows, and each unique field's value free, as when it was made.
pub async fn update_milestone(
    milestone_repo: &dyn MilestoneRepo,
    project_repo: &dyn ProjectRepo,
    clock: &dyn Clock,
    user: &UserId,
    id: MilestoneId,
    input: MilestoneInput,
) -> Result<Milestone, UpdateMilestoneError> {
    let current = milestone_repo
        .get(user, id)
        .await?
        .ok_or(UpdateMilestoneError::NotFound)?;
    let errors = FieldErrors::default();
    let not_yours = project_repo.get(user, input.project_id).await?.is_none();
    let errors = errors.with_when(not_yours, "project_id", crate::shared::form::NOT_YOURS);
    let updated = errors
        .combined(current.update(input, clock.now()))
        .map_err(UpdateMilestoneError::Invalid)?;
    if milestone_repo
        .update(user, &updated)
        .await
        .map_err(refused)?
    {
        Ok(updated)
    } else {
        Err(UpdateMilestoneError::NotFound)
    }
}

/// The repository's error as this use case's: a unique field's value another of the person's
/// milestones has is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> UpdateMilestoneError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => UpdateMilestoneError::Invalid(errors),
            None => UpdateMilestoneError::Repo(RepoError::Conflict(columns)),
        },
        error => UpdateMilestoneError::Repo(error),
    }
}

#[cfg(test)]
#[path = "update_milestone_test.rs"]
mod tests;
