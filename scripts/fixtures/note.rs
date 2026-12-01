//! Note: a person's note, kept on one of their lists.

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::domain::todo_list::TodoListId;

crate::id_newtype!(NoteId);

/// A person's note about one of their lists. It points at the list by id, so the person must own
/// that list too.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    id: NoteId,
    owner: UserId,
    text: String,
    list: TodoListId,
}

impl Note {
    pub fn id(&self) -> NoteId {
        self.id
    }

    pub fn owner(&self) -> UserId {
        self.owner
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn list(&self) -> TodoListId {
        self.list
    }

    pub(crate) fn from_parts(id: NoteId, owner: UserId, text: String, list: TodoListId) -> Note {
        Note {
            id,
            owner,
            text,
            list,
        }
    }

    /// A new note with an id of its own.
    pub fn new(owner: UserId, text: String, list: TodoListId) -> Note {
        Note::from_parts(NoteId::new(), owner, text, list)
    }

    /// Changes the text, which is what a person may edit.
    pub fn edit(&mut self, text: String) {
        self.text = text;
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

#[derive(Debug, PartialEq)]
pub enum NoteError {
    SameList,
}
