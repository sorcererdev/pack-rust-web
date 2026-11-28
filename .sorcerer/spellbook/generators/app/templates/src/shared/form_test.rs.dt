use super::*;

#[test]
fn messages_are_kept_per_field() {
    let errors = FieldErrors::default()
        .with("email", "Enter an email address")
        .with("email", "Too long");

    assert_eq!(errors.for_field("email").len(), 2);
    assert!(errors.for_field("password").is_empty());
}

#[test]
fn merging_keeps_both_sides() {
    let left = FieldErrors::default().with("email", "a");
    let right = FieldErrors::default().with("password", "b");

    let merged = left.merged(right);

    assert_eq!(merged.for_field("email"), ["a"]);
    assert_eq!(merged.for_field("password"), ["b"]);
}

#[test]
fn no_messages_is_ok() {
    assert_eq!(FieldErrors::default().or_ok(3), Ok(3));
    assert!(FieldErrors::default().with("x", "y").or_ok(3).is_err());
}
