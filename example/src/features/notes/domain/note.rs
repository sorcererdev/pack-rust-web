//! Note: a person's note, kept on one of their lists.

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::domain::todo_list::TodoListId;

crate::id_newtype!(NoteId);

/// A person's note about one of their lists. It points at the list by id, so the person must own
/// that list too.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub id: NoteId,
    pub owner: UserId,
    pub text: String,
    pub list: TodoListId,
}

impl Note {
    /// A new note with an id of its own.
    pub fn new(owner: UserId, text: String, list: TodoListId) -> Note {
        Note {
            id: NoteId::new(),
            owner,
            text,
            list,
        }
    }

    /// Changes the text, which is what a person may edit. A text longer than `MAX_TEXT`
    /// characters is refused.
    pub fn edit(&mut self, text: String) -> Result<(), NoteError> {
        self.text = checked_length(text)?;
        Ok(())
    }

    /// Empties the text: a method that takes nothing.
    pub fn clear(&mut self) {
        self.text = String::new();
    }

    /// Shouts the text (upper case) when `shout` is ticked, and adds `suffix` when there is one: a
    /// method whose every parameter may be left empty. Refused when the text grows too long.
    pub fn tidy(&mut self, shout: bool, suffix: Option<String>) -> Result<(), NoteError> {
        let shouted = if shout {
            self.text.to_uppercase()
        } else {
            self.text.clone()
        };
        self.text = checked_length(shouted + suffix.as_deref().unwrap_or_default())?;
        Ok(())
    }

    /// Moves the note to another list. Moving it to the list it is on is refused.
    pub fn relink(&mut self, list: TodoListId) -> Result<(), NoteError> {
        if list == self.list {
            return Err(NoteError::SameList);
        }
        self.list = list;
        Ok(())
    }
}

/// The longest text a note holds, in characters.
pub const MAX_TEXT: usize = 500;

/// `text` when it is at most `MAX_TEXT` characters long.
fn checked_length(text: String) -> Result<String, NoteError> {
    if text.chars().count() > MAX_TEXT {
        Err(NoteError::TooLong { max: MAX_TEXT })
    } else {
        Ok(text)
    }
}

#[derive(Debug, PartialEq)]
pub enum NoteError {
    SameList,
    TooLong { max: usize },
}

/// Test-only code is skipped by the rules `handlers-no-unwrap` and `no-panic` (`except_annotated`):
/// `regenerate.sh` fails in `spellbook check` if this function is reported.
#[cfg(test)]
#[allow(dead_code)]
fn only_for_tests() -> usize {
    if MAX_TEXT == 0 {
        panic!("no text fits");
    }
    "7".parse::<usize>().unwrap() + "1".parse::<usize>().expect("one")
}

#[cfg(test)]
#[path = "note_test.rs"]
mod tests;
