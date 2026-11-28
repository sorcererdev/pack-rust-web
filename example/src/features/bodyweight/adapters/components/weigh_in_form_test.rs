use super::*;

/// The form as a person fills it in, every field good.
fn a_good_form() -> WeighInForm {
    WeighInForm {
        measured_on: "2026-11-27".to_string(),
        kg: "82.5".to_string(),
        note: "Sample text".to_string(),
        fasted: "on".to_string(),
        // good fields
    }
}

#[test]
fn a_good_form_reads_into_the_input() {
    let input = WeighInInput::try_from(a_good_form());

    assert!(input.is_ok(), "{input:?}");
}

/// Every field gets a text its parser refuses: each field that can refuse one (all but an
/// optional text) has its message, so a person sees every problem at once.
#[test]
fn every_field_that_does_not_read_has_its_message() {
    let bad = WeighInForm {
        measured_on: "27/11/2026".to_string(),
        kg: "x".to_string(),
        note: " ".to_string(),
        fasted: "maybe".to_string(),
        // bad fields
    };
    let fallible: &[&str] = &[
        "measured_on",
        "kg",
        "fasted",
        // fallible
    ];

    let errors = WeighInInput::try_from(bad).err().unwrap_or_default();

    for field in fallible {
        assert!(!errors.for_field(field).is_empty(), "{field}: {errors:?}");
    }
    assert_eq!(errors.is_empty(), fallible.is_empty());
}
