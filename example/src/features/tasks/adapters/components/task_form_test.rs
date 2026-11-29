use super::*;
use crate::features::accounts::domain::user::UserId;
use crate::features::tasks::domain::task::sample_input;
use crate::shared::clock::{Clock, FixedClock};

/// The form as a person fills in `input`: its values, shown as the edit form shows them.
fn form_showing(input: &TaskInput) -> TaskForm {
    let made = Task::new(UserId::new(), input.clone(), FixedClock::default().now()).unwrap();
    TaskForm::from(&made)
}

#[test]
fn a_good_form_reads_into_the_input() {
    let sample = sample_input();

    let input = TaskInput::try_from(form_showing(&sample));

    assert_eq!(input.unwrap(), sample);
}

/// Every field gets a text its parser refuses: each field that can refuse one (all but an
/// optional text) has its message, so a person sees every problem at once.
#[test]
fn every_field_that_does_not_read_has_its_message() {
    let bad = TaskForm {
        project_id: "x".to_string(),
        title: " ".to_string(),
        due_on: "27/11/2026".to_string(),
        hours: "x".to_string(),
        notes: " ".to_string(),
        done: "maybe".to_string(),
        // bad fields
        return_to: String::new(),
    };
    let fallible: &[&str] = &[
        "project_id",
        "title",
        "due_on",
        "hours",
        "done",
        // fallible
    ];

    let errors = TaskInput::try_from(bad).err().unwrap_or_default();

    for field in fallible {
        assert!(!errors.for_field(field).is_empty(), "{field}: {errors:?}");
    }
    assert_eq!(errors.is_empty(), fallible.is_empty());
}

#[test]
fn a_form_added_from_a_page_of_this_site_keeps_its_references_and_goes_back_there() {
    let sent = TaskForm {
        return_to: "/elsewhere/7".to_string(),
        ..form_showing(&sample_input())
    };

    let next = TaskFormRow::to_add("/add", TaskFormOptions::default()).after_adding(&sent);

    assert_eq!(next.form.return_to, "/elsewhere/7");
    assert_eq!(next.form.project_id, sent.project_id);
}

#[test]
fn a_form_whose_return_to_is_another_site_comes_back_blank() {
    let sent = TaskForm {
        return_to: "//evil.example".to_string(),
        ..form_showing(&sample_input())
    };

    let next = TaskFormRow::to_add("/add", TaskFormOptions::default()).after_adding(&sent);

    assert_eq!(next.form.return_to, "");
    assert_eq!(next.form.project_id, "");
}

#[test]
fn a_hosted_form_carries_where_it_lives_as_a_hidden_field() {
    let row = TaskFormRow::to_add("/add", TaskFormOptions::default()).returning_to("/elsewhere/7");

    let html = row.render().unwrap();

    assert!(
        html.contains(r#"name="return_to" value="/elsewhere/7""#),
        "{html}"
    );
}
