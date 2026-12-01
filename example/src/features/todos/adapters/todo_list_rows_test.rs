use super::*;

/// `full_sample` over fresh ids: the rows are checked here without a database, so nothing it
/// points at needs to be stored.
fn a_full_sample() -> TodoList {
    full_sample(
        crate::features::accounts::domain::user::UserId::new(),
        crate::features::tags::domain::tag::TagId::new(),
        crate::features::tags::domain::tag::TagId::new(),
        crate::features::tags::domain::tag::TagId::new(),
    )
}

#[test]
fn a_full_sample_comes_back_from_its_rows() {
    let todo_list = a_full_sample();

    assert_eq!(from_rows(to_rows(&todo_list)).unwrap(), todo_list);
}

/// The guide asks the sample for parts at every level and two items in each list, so the round
/// trip proves every table.
#[test]
fn a_full_sample_fills_every_table() {
    let rows = to_rows(&a_full_sample());

    assert!(rows.items.len() >= 2, "items has fewer than two rows");
    assert!(rows.steps.len() >= 2, "steps has fewer than two rows");
}

#[test]
fn a_part_whose_parent_row_is_missing_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.steps.last_mut().unwrap().item_id = ItemId::new();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
fn a_list_with_a_gap_in_its_positions_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.steps.last_mut().unwrap().position += 1;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}
