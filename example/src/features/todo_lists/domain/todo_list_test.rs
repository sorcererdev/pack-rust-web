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
