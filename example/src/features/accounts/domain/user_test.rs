use super::*;
use crate::shared::clock::{Clock, FixedClock};

#[test]
fn a_new_user_has_a_fresh_id_and_the_time_it_was_made() {
    let email = Email::parse("ana@example.test").unwrap();
    let hash = PasswordHash::from_stored("stored".to_string());
    let now = FixedClock::default().now();

    let first = User::new(email.clone(), hash.clone(), now);
    let second = User::new(email, hash, now);

    assert_ne!(first.id, second.id);
    assert_eq!(first.created_at, now);
}
