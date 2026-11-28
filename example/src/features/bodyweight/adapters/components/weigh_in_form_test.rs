use super::*;
use crate::features::accounts::domain::user::UserId;
use crate::features::bodyweight::domain::weigh_in::sample_input;
use crate::shared::clock::{Clock, FixedClock};

/// The form as a person fills in `input`: its values, shown as the edit form shows them.
fn form_showing(input: &WeighInInput) -> WeighInForm {
    let made = WeighIn::new(UserId::new(), input.clone(), FixedClock::default().now()).unwrap();
    WeighInForm::from(&made)
}

#[test]
fn a_good_form_reads_into_the_input() {
    let sample = sample_input();

    let input = WeighInInput::try_from(form_showing(&sample));

    assert_eq!(input.unwrap(), sample);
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
        return_to: String::new(),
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

#[test]
fn a_form_added_from_a_page_of_this_site_keeps_its_references_and_goes_back_there() {
    let sent = WeighInForm {
        return_to: "/elsewhere/7".to_string(),
        ..form_showing(&sample_input())
    };

    let next = WeighInFormRow::to_add("/add", WeighInFormOptions::default()).after_adding(&sent);

    assert_eq!(next.form.return_to, "/elsewhere/7");
}

#[test]
fn a_form_whose_return_to_is_another_site_comes_back_blank() {
    let sent = WeighInForm {
        return_to: "//evil.example".to_string(),
        ..form_showing(&sample_input())
    };

    let next = WeighInFormRow::to_add("/add", WeighInFormOptions::default()).after_adding(&sent);

    assert_eq!(next.form.return_to, "");
}

#[test]
fn a_hosted_form_carries_where_it_lives_as_a_hidden_field() {
    let row =
        WeighInFormRow::to_add("/add", WeighInFormOptions::default()).returning_to("/elsewhere/7");

    let html = row.render().unwrap();

    assert!(
        html.contains(r#"name="return_to" value="/elsewhere/7""#),
        "{html}"
    );
}
