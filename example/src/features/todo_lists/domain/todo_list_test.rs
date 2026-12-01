use super::*;

#[test]
fn each_sample_has_an_id_of_its_own() {
    assert_ne!(sample().id(), sample().id());
}

#[test]
fn rebuilding_the_sample_from_its_getters_gives_an_equal_one() {
    let sample = sample();

    let rebuilt = TodoList::from_parts(
        sample.id(),
        sample.title().to_string(),
        sample.owner(),
        sample.due_on(),
    );

    assert_eq!(rebuilt, sample);
}

#[test]
fn editing_changes_the_values_and_keeps_the_id_and_the_owner() {
    let other = sample();
    let original = sample();
    let mut edited = original.clone();

    edited.edit(other.title().to_string(), other.due_on());

    let expected = TodoList::from_parts(
        original.id(),
        other.title().to_string(),
        original.owner(),
        other.due_on(),
    );
    assert_eq!(edited, expected);
}
