use super::*;

/// `full_sample` over fresh ids: the rows are checked here without a database, so nothing it
/// points at needs to be stored.
fn a_full_sample() -> Exercise {
    full_sample()
}

#[test]
fn a_full_sample_comes_back_from_its_rows() {
    let exercise = a_full_sample();

    assert_eq!(from_rows(to_rows(&exercise)).unwrap(), exercise);
}
