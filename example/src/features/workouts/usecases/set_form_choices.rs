//! The choices of the set form's `<select>`s: for each reference, the person's own
//! rows.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

/// How many of a person's rows each `<select>` of the set form offers, newest
/// first.
pub const SET_CHOICES: u32 = 500;

/// One list of choices per reference of the form.
#[derive(Debug, Clone, Default)]
pub struct SetFormChoices {
    pub workout: crate::shared::form::Choices,
    pub exercise: crate::shared::form::Choices,
}

/// For each reference of the set form, `user`'s own rows, at most
/// `SET_CHOICES` of them, newest first, each named by its `label()`.
#[allow(
    unused_variables,
    reason = "a model without references has no choices to read"
)]
pub async fn set_form_choices(
    workout_repo: &dyn WorkoutRepo,
    exercise_repo: &dyn ExerciseRepo,
    user: &UserId,
) -> Result<SetFormChoices, RepoError> {
    Ok(SetFormChoices {
        workout: crate::shared::form::Choices::new(
            workout_repo
                .list(user, SET_CHOICES, 0)
                .await?
                .iter()
                .map(|row| (row.id, row.label())),
        ),
        exercise: crate::shared::form::Choices::new(
            exercise_repo
                .list(user, SET_CHOICES, 0)
                .await?
                .iter()
                .map(|row| (row.id, row.label())),
        ),
    })
}

#[cfg(test)]
#[path = "set_form_choices_test.rs"]
mod tests;
