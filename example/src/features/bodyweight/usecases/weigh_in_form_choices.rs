//! The choices of the weigh in form's `<select>`s: for each reference, the person's own
//! rows.

use crate::features::accounts::domain::user::UserId;
use crate::shared::repo::RepoError;

/// How many of a person's rows each `<select>` of the weigh in form offers, newest
/// first.
pub const WEIGH_IN_CHOICES: u32 = 500;

/// One list of choices per reference of the form.
#[derive(Debug, Clone, Default)]
pub struct WeighInFormChoices {
}

/// For each reference of the weigh in form, `user`'s own rows, at most
/// `WEIGH_IN_CHOICES` of them, newest first, each named by its `label()`.
#[allow(unused_variables, reason = "a model without references has no choices to read")]
pub async fn weigh_in_form_choices(
    user: &UserId,
) -> Result<WeighInFormChoices, RepoError> {
    Ok(WeighInFormChoices {
    })
}

#[cfg(test)]
#[path = "weigh_in_form_choices_test.rs"]
mod tests;
