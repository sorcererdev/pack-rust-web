use super::*;

/// The form as a person fills it in, every field good.
fn a_good_form() -> WorkoutForm {
    WorkoutForm {
        performed_on: "2026-11-27".to_string(),
        started_at: "2026-11-27T18:30".to_string(),
        notes: "Sample text".to_string(),
        // good fields
    }
}

#[test]
fn a_good_form_reads_into_the_input() {
    let input = WorkoutInput::try_from(a_good_form());

    assert!(input.is_ok(), "{input:?}");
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
