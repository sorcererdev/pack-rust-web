//! The choices of the exercise form's `<select>`s: for each reference, the person's own
//! rows.

use crate::features::accounts::domain::user::UserId;
use crate::shared::repo::RepoError;

/// How many of a person's rows each `<select>` of the exercise form offers, newest
/// first.
pub const EXERCISE_CHOICES: u32 = 500;

/// One list of choices per reference of the form.
#[derive(Debug, Clone, Default)]
pub struct ExerciseFormChoices {
}

/// For each reference of the exercise form, `user`'s own rows, at most
/// `EXERCISE_CHOICES` of them, newest first, each named by its `label()`.
#[allow(unused_variables, reason = "a model without references has no choices to read")]
pub async fn exercise_form_choices(
    user: &UserId,
) -> Result<ExerciseFormChoices, RepoError> {
    Ok(ExerciseFormChoices {
    })
}

#[cfg(test)]
#[path = "exercise_form_choices_test.rs"]
mod tests;
