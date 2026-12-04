//! The choices of the project form's `<select>`s: for each reference, the person's own
//! rows.

use crate::features::accounts::domain::user::UserId;
use crate::shared::repo::RepoError;

/// How many of a person's rows each `<select>` of the project form offers, newest
/// first.
pub const PROJECT_CHOICES: u32 = 500;

/// One list of choices per reference of the form.
#[derive(Debug, Clone, Default)]
pub struct ProjectFormChoices {}

/// For each reference of the project form, `user`'s own rows, at most
/// `PROJECT_CHOICES` of them, newest first, each named by its `label()`.
#[allow(
    unused_variables,
    reason = "a model without references has no choices to read"
)]
pub async fn project_form_choices(user: &UserId) -> Result<ProjectFormChoices, RepoError> {
    Ok(ProjectFormChoices {})
}

#[cfg(test)]
#[path = "project_form_choices_test.rs"]
mod tests;
