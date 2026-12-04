//! A query: one note of the person's, whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::notes::domain::note::Note;
use crate::features::notes::domain::note::NoteId;
use crate::features::notes::ports::note_repo::NoteRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum FindNoteError {
    /// There is no note with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// The note with this id, when it is `user`'s; another person's is `NotFound`, as a
/// missing one is.
pub async fn find_note(
    note_repo: &dyn NoteRepo,
    user: &UserId,
    id: &NoteId,
) -> Result<Note, FindNoteError> {
    note_repo
        .find(user, id)
        .await?
        .ok_or(FindNoteError::NotFound)
}

#[cfg(test)]
#[path = "find_note_test.rs"]
mod tests;
