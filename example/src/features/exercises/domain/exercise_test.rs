use super::*;
use crate::shared::clock::{Clock, FixedClock};

/// An input every rule of the fields accepts.
fn an_input() -> ExerciseInput {
    ExerciseInput {
        name: crate::shared::test::sample_text(),
        muscle_group: Some(crate::shared::test::sample_text()),
        notes: Some(crate::shared::test::sample_text()),
        // fields
    }
}

#[test]
fn new_keeps_the_input_for_its_user() {
    let user = UserId::new();
    let now = FixedClock::default().now();
    let input = an_input();

    let made = Exercise::new(user, input.clone(), now).unwrap();

    assert_eq!(made.user_id, user);
    assert_eq!(made.as_input(), input);
    assert_eq!((made.created_at, made.updated_at), (now, now));
}

#[test]
fn new_refuses_an_empty_name() {
    let mut input = an_input();
    input.name = " ".to_string();

    let errors = Exercise::new(UserId::new(), input, FixedClock::default().now()).unwrap_err();

    assert_eq!(errors.for_field("name"), ["Fill this in"]);
}

#[test]
fn update_keeps_the_id_the_owner_and_the_time_it_was_made() {
    let now = FixedClock::default().now();
    let made = Exercise::new(UserId::new(), an_input(), now).unwrap();
    let later = now + time::Duration::hours(1);
    let input = an_input();

    let updated = made.clone().update(input.clone(), later).unwrap();

    assert_eq!(
        (updated.id, updated.user_id, updated.created_at),
        (made.id, made.user_id, made.created_at)
    );
    assert_eq!(updated.as_input(), input);
    assert_eq!(updated.updated_at, later);
}

#[test]
fn a_sample_has_a_label() {
    let made = Exercise::new(UserId::new(), an_input(), FixedClock::default().now()).unwrap();

    assert!(!made.label().is_empty());
}
