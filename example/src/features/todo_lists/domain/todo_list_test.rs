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

    edited.edit(other.title.clone(), other.due_on);

    let expected = TodoList {
        id: original.id,
        title: other.title.clone(),
        owner: original.owner,
        due_on: other.due_on,
    };
    assert_eq!(edited, expected);
}
