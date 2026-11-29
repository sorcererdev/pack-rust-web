//! Adds a new milestone to a person's milestones.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::milestone::Milestone;
use crate::features::projects::domain::milestone::MilestoneInput;
use crate::features::projects::domain::milestone::UNIQUE;
use crate::features::projects::ports::milestone_repo::MilestoneRepo;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::shared::clock::Clock;
use crate::shared::form::{FieldErrors, conflict_errors};
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum CreateMilestoneError {
    /// A field breaks a rule, or names a row that is not the person's own.
    #[error("invalid input")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// A new milestone of `user`'s from `input`, stored and returned. Each reference must be
/// one of the person's own rows: another person's id gets "Choose one of yours", with every
/// other problem of the input, and nothing is stored. A value of a unique field (`UNIQUE`) that
/// another of the person's milestones has gets "Already taken".
pub async fn create_milestone(
    milestone_repo: &dyn MilestoneRepo,
    project_repo: &dyn ProjectRepo,
    clock: &dyn Clock,
    user: &UserId,
    input: MilestoneInput,
) -> Result<Milestone, CreateMilestoneError> {
    let errors = FieldErrors::default();
    let not_yours = project_repo.get(user, input.project_id).await?.is_none();
    let errors = errors.with_when(not_yours, "project_id", crate::shared::form::NOT_YOURS);
    let milestone = errors
        .combined(Milestone::new(*user, input, clock.now()))
        .map_err(CreateMilestoneError::Invalid)?;
    milestone_repo
        .insert(user, &milestone)
        .await
        .map_err(refused)?;
    Ok(milestone)
}

/// The repository's error as this use case's: a unique field's value the person has used
/// already is a message on that field; any other error stays a storage error.
fn refused(error: RepoError) -> CreateMilestoneError {
    match error {
        RepoError::Conflict(columns) => match conflict_errors(&columns, UNIQUE) {
            Some(errors) => CreateMilestoneError::Invalid(errors),
            None => CreateMilestoneError::Repo(RepoError::Conflict(columns)),
        },
        error => CreateMilestoneError::Repo(error),
    }
}

#[cfg(test)]
#[path = "create_milestone_test.rs"]
mod tests;
