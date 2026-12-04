//! A command: `relink` on one of the person's notes, saved whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::notes::domain::note::*;
use crate::features::notes::ports::note_repo::NoteRepo;
use crate::shared::repo::RepoError;

/// What the person gives `Note::relink`.
#[derive(Debug, Clone, PartialEq)]
pub struct RelinkNoteInput {
    pub list: crate::features::todos::domain::todo_list::TodoListId,
}

#[derive(Debug, thiserror::Error)]
pub enum RelinkNoteError {
    /// There is no note with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    /// A reference in the input names a row that is not the person's own, or no row at all. It
    /// carries the input's field: `NotYours { field: "list" }`.
    #[error("{field} is not one of yours")]
    NotYours { field: &'static str },
    /// The note refused; nothing was saved.
    #[error("refused: {0:?}")]
    Refused(NoteError),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Calls `relink` on the note with this id, when it is `user`'s, and
/// saves the whole note. Each reference in the input to a root that is one person's
/// must be `user`'s, checked first (`NotYours`). Another person's
/// note is `NotFound`, as a missing one is. A refusal saves nothing.
pub async fn relink_note(
    note_repo: &dyn NoteRepo,
    list_repo: &dyn crate::features::todos::ports::todo_list_repo::TodoListRepo,
    user: &UserId,
    id: &NoteId,
    input: RelinkNoteInput,
) -> Result<(), RelinkNoteError> {
    let RelinkNoteInput { list } = input;
    if list_repo.find(user, &list).await?.is_none() {
        return Err(RelinkNoteError::NotYours { field: "list" });
    }
    let mut note = note_repo
        .find(user, id)
        .await?
        .ok_or(RelinkNoteError::NotFound)?;
    note.relink(list).map_err(RelinkNoteError::Refused)?;
    note_repo.save(&note).await?;
    Ok(())
}

#[cfg(test)]
#[path = "relink_note_test.rs"]
mod tests;
