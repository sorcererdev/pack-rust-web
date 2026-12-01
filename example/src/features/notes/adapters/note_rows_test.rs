use super::*;

/// `full_sample` over fresh ids: the rows are checked here without a database, so nothing it
/// points at needs to be stored.
fn a_full_sample() -> Note {
    full_sample(
        crate::features::accounts::domain::user::UserId::new(),
        crate::features::todos::domain::todo_list::TodoListId::new(),
    )
}

#[test]
fn a_full_sample_comes_back_from_its_rows() {
    let note = a_full_sample();

    assert_eq!(from_rows(to_rows(&note)).unwrap(), note);
}
