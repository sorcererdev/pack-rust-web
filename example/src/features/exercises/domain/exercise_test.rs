use super::*;

#[test]
fn each_sample_has_an_id_of_its_own() {
    assert_ne!(sample().id, sample().id);
}

#[test]
fn editing_changes_the_values_and_keeps_the_id_and_the_owner() {
    let other = sample();
    let original = sample();
    let mut edited = original.clone();

    edited.edit(other.name.clone(), other.added_on);

    let expected = Exercise {
        id: original.id,
        name: other.name.clone(),
        added_on: other.added_on,
    };
    assert_eq!(edited, expected);
}
