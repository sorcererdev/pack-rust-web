//! The choices of the milestone form's `<select>`s: for each reference, the person's own
//! rows.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::shared::repo::RepoError;

/// How many of a person's rows each `<select>` of the milestone form offers, newest
/// first.
pub const MILESTONE_CHOICES: u32 = 500;

/// One list of choices per reference of the form.
#[derive(Debug, Clone, Default)]
pub struct MilestoneFormChoices {
    pub project: crate::shared::form::Choices,
}

/// For each reference of the milestone form, `user`'s own rows, at most
/// `MILESTONE_CHOICES` of them, newest first, each named by its `label()`.
#[allow(
    unused_variables,
    reason = "a model without references has no choices to read"
)]
pub async fn milestone_form_choices(
    project_repo: &dyn ProjectRepo,
    user: &UserId,
) -> Result<MilestoneFormChoices, RepoError> {
    Ok(MilestoneFormChoices {
        project: crate::shared::form::Choices::new(
            project_repo
                .list(user, MILESTONE_CHOICES, 0)
                .await?
                .iter()
                .map(|row| (row.id, row.label())),
        ),
    })
}

#[cfg(test)]
#[path = "milestone_form_choices_test.rs"]
mod tests;
