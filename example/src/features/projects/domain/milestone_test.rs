use super::*;
use crate::shared::clock::{Clock, FixedClock};

#[test]
fn new_keeps_the_input_for_its_user() {
    let user = UserId::new();
    let now = FixedClock::default().now();
    let input = sample_input();

    let made = Milestone::new(user, input.clone(), now).unwrap();

    assert_eq!(made.user_id, user);
    assert_eq!(made.as_input(), input);
    assert_eq!((made.created_at, made.updated_at), (now, now));
}

#[test]
fn new_refuses_an_empty_title() {
    let mut input = sample_input();
    input.title = " ".to_string();

    let errors = Milestone::new(UserId::new(), input, FixedClock::default().now()).unwrap_err();

    assert_eq!(errors.for_field("title"), ["Fill this in"]);
}

#[test]
fn update_keeps_the_id_the_owner_and_the_time_it_was_made() {
    let now = FixedClock::default().now();
    let made = Milestone::new(UserId::new(), sample_input(), now).unwrap();
    let later = now + time::Duration::hours(1);
    let input = sample_input();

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
    let made = Milestone::new(UserId::new(), sample_input(), FixedClock::default().now()).unwrap();

    assert!(!made.label().is_empty());
}
