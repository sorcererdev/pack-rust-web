use super::*;
use crate::shared::clock::{Clock, FixedClock};

#[test]
fn a_name_is_trimmed() {
    let exercise =
        Exercise::new(UserId::new(), "  Back squat ", FixedClock::default().now()).unwrap();

    assert_eq!(exercise.name, "Back squat");
}

#[test]
fn an_empty_name_is_an_error_on_the_name_field() {
    let errors = Exercise::new(UserId::new(), "   ", FixedClock::default().now()).unwrap_err();

    assert_eq!(errors.for_field("name").len(), 1);
}
