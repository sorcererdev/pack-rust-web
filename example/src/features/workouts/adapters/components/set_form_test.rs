use super::*;
use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::set::sample_input;
use crate::shared::clock::{Clock, FixedClock};

/// The form as a person fills in `input`: its values, shown as the edit form shows them.
fn form_showing(input: &SetInput) -> SetForm {
    let made = Set::new(UserId::new(), input.clone(), FixedClock::default().now()).unwrap();
    SetForm::from(&made)
}

#[test]
fn a_good_form_reads_into_the_input() {
    let sample = sample_input();

    let input = SetInput::try_from(form_showing(&sample));

    assert_eq!(input.unwrap(), sample);
}

/// Every field gets a text its parser refuses: each field that can refuse one (all but an
/// optional text) has its message, so a person sees every problem at once.
#[test]
fn every_field_that_does_not_read_has_its_message() {
    let bad = SetForm {
        workout_id: "x".to_string(),
        exercise_id: "x".to_string(),
        reps: "x".to_string(),
        weight_kg: "x".to_string(),
        rpe: "x".to_string(),
        // bad fields
    };
    let fallible: &[&str] = &[
        "workout_id",
        "exercise_id",
        "reps",
        "weight_kg",
        "rpe",
        // fallible
    ];

    let errors = SetInput::try_from(bad).err().unwrap_or_default();

    for field in fallible {
        assert!(!errors.for_field(field).is_empty(), "{field}: {errors:?}");
    }
    assert_eq!(errors.is_empty(), fallible.is_empty());
}
