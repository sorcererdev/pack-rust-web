// spellbook:owned by persistence. Edits are lost: spellbook sync writes this file again (template .sorcerer/spellbook/generators/persistence/templates/rows_test.rs.dt, inputs in .sorcerer/spellbook/owned.toml).
use super::*;

/// `full_sample` over fresh ids: the rows are checked here without a database, so nothing it
/// points at needs to be stored.
#[rustfmt::skip]
fn a_full_sample() -> TodoList {
    full_sample(
        UserId::new(),
        TagId::new(),
        TagId::new(),
        TagId::new(),
    )
}

#[test]
#[rustfmt::skip]
fn a_full_sample_comes_back_from_its_rows() {
    let todo_list = a_full_sample();

    assert_eq!(from_rows(to_rows(&todo_list)).unwrap(), todo_list);
}

/// The todo list itself as the second and third items of a list are sampled: its optional
/// fields empty, then its optional parts too, and its enums at their next variants.
#[test]
#[rustfmt::skip]
fn the_sample_at_each_place_in_a_list_comes_back_from_its_rows() {
    for place in 0..3 {
        let todo_list = Sample {
            owner: UserId::new(),
            todo_list_tag: TagId::new(),
            estimate_category: TagId::new(),
            blocker_waiting_on_tag: TagId::new(),
            place,
        }
        .todo_lists();

        assert_eq!(from_rows(to_rows(&todo_list)).unwrap(), todo_list, "place {place}");
    }
}

/// The sample has three items in each list and parts at every level, so the round trip proves
/// every table.
#[test]
#[rustfmt::skip]
fn a_full_sample_fills_every_table() {
    let rows = to_rows(&a_full_sample());

    assert!(rows.items.len() >= 2, "items has fewer than two rows");
    assert!(!rows.estimates.is_empty(), "estimates has no rows");
    assert!(rows.item_labels.len() >= 2, "item_labels has fewer than two rows");
    assert!(rows.steps.len() >= 2, "steps has fewer than two rows");
}

#[test]
#[rustfmt::skip]
fn a_items_row_whose_parent_row_is_missing_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.items.last_mut().unwrap().list_id = TodoListId::new();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_gap_in_the_positions_of_items_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.items.last_mut().unwrap().position += 1;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_items_blocker_kind_that_names_no_variant_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.items.first_mut().unwrap().blocker_kind = Some("no such variant".to_owned());

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_estimates_row_whose_parent_row_is_missing_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.estimates.last_mut().unwrap().item_id = ItemId::new();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_second_estimates_row_for_one_items_row_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    let second = rows.estimates.first().unwrap().clone();
    rows.estimates.push(second);

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_estimates_amount_out_of_range_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.estimates.first_mut().unwrap().amount = i64::MIN;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_estimates_unit_that_names_no_variant_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.estimates.first_mut().unwrap().unit = "no such variant".to_owned();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_item_labels_row_whose_parent_row_is_missing_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.item_labels.last_mut().unwrap().item_id = ItemId::new();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_gap_in_the_positions_of_item_labels_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.item_labels.last_mut().unwrap().position += 1;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_steps_row_whose_parent_row_is_missing_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.steps.last_mut().unwrap().item_id = ItemId::new();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_gap_in_the_positions_of_steps_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.steps.last_mut().unwrap().position += 1;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_steps_effort_amount_out_of_range_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.steps.first_mut().unwrap().effort_amount = i64::MIN;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_steps_effort_unit_that_names_no_variant_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.steps.first_mut().unwrap().effort_unit = "no such variant".to_owned();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_steps_hold_reason_kind_that_names_no_variant_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.steps.first_mut().unwrap().hold_reason_kind = Some("no such variant".to_owned());

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}
