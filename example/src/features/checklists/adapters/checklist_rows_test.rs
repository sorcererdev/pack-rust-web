// spellbook:owned by persistence. Edits are lost: spellbook sync writes this file again (template .sorcerer/spellbook/generators/persistence/templates/rows_test.rs.dt, inputs in .sorcerer/spellbook/owned.toml).
use super::*;

/// `full_sample` over fresh ids: the rows are checked here without a database, so nothing it
/// points at needs to be stored.
#[rustfmt::skip]
fn a_full_sample() -> Checklist {
    full_sample(
        TagId::new(),
        TagId::new(),
    )
}

#[test]
#[rustfmt::skip]
fn a_full_sample_comes_back_from_its_rows() {
    let checklist = a_full_sample();

    assert_eq!(from_rows(to_rows(&checklist)).unwrap(), checklist);
}

/// The checklist itself as the second and third items of a list are sampled: its optional
/// fields empty, then its optional parts too, and its enums at their next variants.
#[test]
#[rustfmt::skip]
fn the_sample_at_each_place_in_a_list_comes_back_from_its_rows() {
    for place in 0..3 {
        let checklist = Sample {
            checklist_tag: TagId::new(),
            needs_work_of_tag: TagId::new(),
            place,
        }
        .checklists();

        assert_eq!(from_rows(to_rows(&checklist)).unwrap(), checklist, "place {place}");
    }
}

/// The sample has three items in each list and parts at every level, so the round trip proves
/// every table.
#[test]
#[rustfmt::skip]
fn a_full_sample_fills_every_table() {
    let rows = to_rows(&a_full_sample());

    assert!(rows.sections.len() >= 2, "sections has fewer than two rows");
    assert!(rows.section_keywords.len() >= 2, "section_keywords has fewer than two rows");
    assert!(rows.actions.len() >= 2, "actions has fewer than two rows");
}

#[test]
#[rustfmt::skip]
fn a_sections_row_whose_parent_row_is_missing_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.sections.last_mut().unwrap().checklist_id = ChecklistId::new();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_gap_in_the_positions_of_sections_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.sections.last_mut().unwrap().position += 1;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_sections_time_box_minutes_out_of_range_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.sections.first_mut().unwrap().time_box_minutes = Some(i64::MIN);

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_section_keywords_row_whose_parent_row_is_missing_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.section_keywords.last_mut().unwrap().section_id = SectionId::new();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_gap_in_the_positions_of_section_keywords_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.section_keywords.last_mut().unwrap().position += 1;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_actions_row_whose_parent_row_is_missing_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.actions.last_mut().unwrap().section_id = SectionId::new();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_gap_in_the_positions_of_actions_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.actions.last_mut().unwrap().position += 1;

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_actions_check_that_names_no_variant_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.actions.first_mut().unwrap().check = "no such variant".to_owned();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}

#[test]
#[rustfmt::skip]
fn a_actions_needs_kind_that_names_no_variant_does_not_read() {
    let mut rows = to_rows(&a_full_sample());
    rows.actions.first_mut().unwrap().needs_kind = "no such variant".to_owned();

    assert!(matches!(from_rows(rows), Err(RepoError::Corrupt(_))));
}
