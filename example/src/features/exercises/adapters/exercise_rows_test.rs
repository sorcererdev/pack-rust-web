// spellbook:owned by persistence. Edits are lost: spellbook sync writes this file again (template .sorcerer/spellbook/generators/persistence/templates/rows_test.rs.dt, inputs in .sorcerer/spellbook/owned.toml).
use super::*;

/// `full_sample` over fresh ids: the rows are checked here without a database, so nothing it
/// points at needs to be stored.
#[rustfmt::skip]
fn a_full_sample() -> Exercise {
    full_sample(
    )
}

#[test]
#[rustfmt::skip]
fn a_full_sample_comes_back_from_its_rows() {
    let exercise = a_full_sample();

    assert_eq!(from_rows(to_rows(&exercise)).unwrap(), exercise);
}
