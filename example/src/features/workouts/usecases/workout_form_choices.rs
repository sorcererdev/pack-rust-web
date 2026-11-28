//! The choices of the workout form's `<select>`s: for each reference, the person's own
//! rows.

use crate::features::accounts::domain::user::UserId;
use crate::shared::repo::RepoError;

/// How many of a person's rows each `<select>` of the workout form offers, newest
/// first.
pub const WORKOUT_CHOICES: u32 = 500;

/// One list of choices per reference of the form.
#[derive(Debug, Clone, Default)]
pub struct WorkoutFormChoices {
}

/// For each reference of the workout form, `user`'s own rows, at most
/// `WORKOUT_CHOICES` of them, newest first, each named by its `label()`.
#[allow(unused_variables, reason = "a model without references has no choices to read")]
pub async fn workout_form_choices(
    user: &UserId,
) -> Result<WorkoutFormChoices, RepoError> {
    Ok(WorkoutFormChoices {
    })
}

#[cfg(test)]
#[path = "workout_form_choices_test.rs"]
mod tests;
