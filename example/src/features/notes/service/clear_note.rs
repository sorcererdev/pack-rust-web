//! A command: `clear` on one of the person's notes, saved whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::notes::domain::note::*;
use crate::features::notes::ports::note_repo::NoteRepo;
use crate::shared::repo::RepoError;

/// What the person gives `Note::clear`.
#[derive(Debug, Clone, PartialEq)]
pub struct ClearNoteInput {}

#[derive(Debug, thiserror::Error)]
pub enum ClearNoteError {
    /// There is no note with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    /// A reference in the input names a row that is not the person's own, or no row at all. It
    /// carries the input's field: `NotYours { field: "list" }`.
    #[error("{field} is not one of yours")]
    NotYours { field: &'static str },
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Calls `clear` on the note with this id, when it is `user`'s, and
/// saves the whole note. Each reference in the input to a root that is one person's
/// must be `user`'s, checked first (`NotYours`). Another person's
/// note is `NotFound`, as a missing one is. A refusal saves nothing.
pub async fn clear_note(
    note_repo: &dyn NoteRepo,
    user: &UserId,
    id: &NoteId,
    input: ClearNoteInput,
) -> Result<(), ClearNoteError> {
    let ClearNoteInput {} = input;
    let mut note = note_repo
        .find(user, id)
        .await?
        .ok_or(ClearNoteError::NotFound)?;
    note.clear();
    note_repo.save(&note).await?;
    Ok(())
}

#[cfg(test)]
#[path = "clear_note_test.rs"]
mod tests;
