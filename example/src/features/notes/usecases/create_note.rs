//! A command: makes a new note for the person who asks.

use crate::features::accounts::domain::user::UserId;
use crate::features::notes::domain::note::*;
use crate::features::notes::ports::note_repo::NoteRepo;
use crate::shared::repo::RepoError;

/// What the person gives to make a note: what `Note::new` takes,
/// but the owner.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateNoteInput {
    pub text: String,
    pub list: crate::features::todos::domain::todo_list::TodoListId,
}

#[derive(Debug, thiserror::Error)]
pub enum CreateNoteError {
    /// A reference in the input names a row that is not the person's own, or no row at all. It
    /// carries the input's field: `NotYours { field: "list" }`.
    #[error("{field} is not one of yours")]
    NotYours { field: &'static str },
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Makes a note from `input` for `user`, saves it and gives its id. Each
/// reference to a root that is one person's must be `user`'s, checked before anything else:
/// another person's id, or a missing one, is `NotYours` and nothing is saved.
pub async fn create_note(
    note_repo: &dyn NoteRepo,
    list_repo: &dyn crate::features::todos::ports::todo_list_repo::TodoListRepo,
    user: &UserId,
    input: CreateNoteInput,
) -> Result<NoteId, CreateNoteError> {
    let CreateNoteInput { text, list } = input;
    if list_repo.find(user, &list).await?.is_none() {
        return Err(CreateNoteError::NotYours { field: "list" });
    }
    let note = Note::new(*user, text, list);
    note_repo.save(&note).await?;
    Ok(note.id())
}

#[cfg(test)]
#[path = "create_note_test.rs"]
mod tests;
