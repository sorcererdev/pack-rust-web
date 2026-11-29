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

#[test]
fn errors_from_problems_keep_only_the_fields_that_failed() {
    let errors =
        FieldErrors::from_problems([("points", int("x").err()), ("hours", float("2").err())]);

    assert_eq!(errors.for_field("points"), ["Enter a whole number"]);
    assert!(errors.for_field("hours").is_empty());
}

#[test]
fn combined_keeps_every_message() {
    let ours = FieldErrors::default().with("a", "x");

    assert_eq!(
        FieldErrors::default().combined(Ok::<_, FieldErrors>(1)),
        Ok(1)
    );
    assert!(ours.clone().combined(Ok::<_, FieldErrors>(1)).is_err());
    let both = ours.combined(Err::<i32, _>(FieldErrors::default().with("b", "y")));
    assert_eq!(both.unwrap_err().for_field("b"), ["y"]);
}

#[test]
fn text_must_be_filled_in() {
    assert_eq!(text("  Back squat "), Ok("Back squat".to_string()));
    assert_eq!(text("  "), Err("Fill this in".to_string()));
}

#[test]
fn int_reads_whole_numbers() {
    assert_eq!(int("12"), Ok(12));
    assert!(int("x").is_err());
    assert!(int("1.5").is_err());
}

#[test]
fn float_reads_finite_numbers() {
    assert_eq!(float("1.5"), Ok(1.5));
    assert!(float("NaN").is_err());
    assert!(float("inf").is_err());
}

#[test]
fn boolean_reads_a_checkbox() {
    assert_eq!(boolean("on"), Ok(true));
    assert_eq!(boolean(""), Ok(false));
    assert!(boolean("maybe").is_err());
}

#[test]
fn date_reads_iso_dates() {
    assert_eq!(date("2026-11-27"), Ok(time::macros::date!(2026 - 11 - 27)));
    assert!(date("27/11/2026").is_err());
}

#[test]
fn datetime_reads_a_local_time_as_utc() {
    let expected = time::macros::datetime!(2026-11-27 18:30 UTC);

    assert_eq!(datetime("2026-11-27T18:30"), Ok(expected));
    assert_eq!(datetime("2026-11-27T18:30:00"), Ok(expected));
    assert_eq!(shown_datetime(&expected), "2026-11-27T18:30");
}

#[test]
fn optional_is_none_when_empty() {
    assert_eq!(optional("", int), Ok(None));
    assert_eq!(optional("4", int), Ok(Some(4)));
    assert!(optional("x", int).is_err());
}

#[test]
fn id_reads_the_text_of_an_id() {
    let stored = uuid::Uuid::now_v7();

    assert_eq!(id::<uuid::Uuid>(&stored.to_string()), Ok(stored));
    assert_eq!(id::<uuid::Uuid>("x"), Err("Choose one".to_string()));
}

#[test]
fn choices_find_their_labels() {
    let choices = Choices::new([(1, "one".to_string()), (2, "two".to_string())]);

    assert_eq!(choices.label_of(2), "two");
    assert_eq!(choices.label_of(3), "");
    assert_eq!(choices.all().len(), 2);
}

fn columns(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn a_conflict_on_a_unique_field_is_taken_on_that_field() {
    let errors = conflict_errors(&columns(&["user_id", "name"]), &["name"]);

    assert_eq!(errors.unwrap().for_field("name"), [TAKEN]);
}

#[test]
fn the_first_unique_field_the_columns_name_gets_the_message() {
    let errors = conflict_errors(&columns(&["user_id", "code"]), &["name", "code"]).unwrap();

    assert_eq!(errors.for_field("code"), [TAKEN]);
    assert!(errors.for_field("name").is_empty());
}

#[test]
fn a_conflict_on_no_unique_field_is_none() {
    assert_eq!(conflict_errors(&columns(&["user_id", "name"]), &[]), None);
    assert_eq!(conflict_errors(&columns(&[]), &["name"]), None);
}
