use super::*;
use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::sample_input;
use crate::shared::clock::{Clock, FixedClock};

/// The form as a person fills it in, every field good: the sample input, as its form shows it.
fn a_good_form() -> WorkoutForm {
    let made = Workout::new(UserId::new(), sample_input(), FixedClock::default().now()).unwrap();
    WorkoutForm::from(&made)
}

#[test]
fn a_good_form_reads_into_the_input() {
    let input = WorkoutInput::try_from(a_good_form());

    assert_eq!(input.unwrap(), sample_input());
}

/// Every field gets a text its parser refuses: each field that can refuse one (all but an
/// optional text) has its message, so a person sees every problem at once.
#[test]
fn every_field_that_does_not_read_has_its_message() {
    let bad = WorkoutForm {
        performed_on: "27/11/2026".to_string(),
        started_at: "x".to_string(),
        notes: " ".to_string(),
        // bad fields
    };
    let fallible: &[&str] = &[
        "performed_on",
        "started_at",
        // fallible
    ];

    let errors = WorkoutInput::try_from(bad).err().unwrap_or_default();

    for field in fallible {
        assert!(!errors.for_field(field).is_empty(), "{field}: {errors:?}");
    }
    assert_eq!(errors.is_empty(), fallible.is_empty());
}
