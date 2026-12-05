// spellbook:owned by persistence. Edits are lost: spellbook sync writes this file again (template .sorcerer/spellbook/generators/persistence/templates/rows_test.rs.dt, inputs in .sorcerer/spellbook/owned.toml).
use super::*;

/// `full_sample` over fresh ids: the rows are checked here without a database, so nothing it
/// points at needs to be stored.
#[rustfmt::skip]
fn a_full_sample() -> Workout {
    full_sample(
        UserId::new(),
        ExerciseId::new(),
    )
}

#[test]
#[rustfmt::skip]
fn a_full_sample_comes_back_from_its_rows() {
    let workout = a_full_sample();

    assert_eq!(from_rows(to_rows(&workout)).unwrap(), workout);
}

/// The workout itself as the second and third items of a list are sampled: its optional
/// fields empty, then its optional parts too, and its enums at their next variants.
#[test]
#[rustfmt::skip]
fn the_sample_at_each_place_in_a_list_comes_back_from_its_rows() {
    for place in 0..3 {
        let workout = Sample {
            owner: UserId::new(),
            entry_exercise: ExerciseId::new(),
            place,
        }
        .workouts();

        assert_eq!(from_rows(to_rows(&workout)).unwrap(), workout, "place {place}");
    }
}

/// The sample has three items in each list and parts at every level, so the round trip proves
/// every table.
#[test]
#[rustfmt::skip]
fn a_full_sample_fills_every_table() {
    let rows = to_rows(&a_full_sample());

    assert!(rows.entries.len() >= 2, "entries has fewer than two rows");
    assert!(rows.sets.len() >= 2, "sets has fewer than two rows");
}

#[test]
#[rustfmt::skip]
fn a_entries_row_whose_parent_row_is_missing_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.entries.last_mut().unwrap().workout_id = WorkoutId::new();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_gap_in_the_positions_of_entries_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.entries.last_mut().unwrap().position += 1;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_sets_row_whose_parent_row_is_missing_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.sets.last_mut().unwrap().entry_id = EntryId::new();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_gap_in_the_positions_of_sets_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.sets.last_mut().unwrap().position += 1;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}
