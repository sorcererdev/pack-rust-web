use super::*;
use crate::features::accounts::domain::user::UserId;

fn a_note(text: &str) -> Note {
    Note::new(UserId::new(), text.to_owned(), TodoListId::new())
}

#[test]
fn relink_to_the_same_list_is_refused() {
    let mut note = a_note("Bring the ladder");
    let list = note.list();

    assert_eq!(note.relink(list), Err(NoteError::SameList));
}

#[test]
fn a_text_over_the_limit_is_refused() {
    let mut note = a_note("Bring the ladder");

    let edited = note.edit("x".repeat(MAX_TEXT + 1));

    assert_eq!(edited, Err(NoteError::TooLong { max: MAX_TEXT }));
    assert_eq!(note.text(), "Bring the ladder");
}

#[test]
fn tidy_shouts_and_adds_the_suffix() {
    let mut note = a_note("bring the ladder");

    note.tidy(true, Some("!".to_owned())).unwrap();

    assert_eq!(note.text(), "BRING THE LADDER!");
}
