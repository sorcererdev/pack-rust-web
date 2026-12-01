//! A command: removes one note of the person's, with all its parts.

use crate::features::accounts::domain::user::UserId;
use crate::features::notes::domain::note::NoteId;
use crate::features::notes::ports::note_repo::NoteRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteNoteError {
    /// There is no note with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    /// Other rows still point at it (the database's message): it stays.
    #[error("still in use: {0}")]
    InUse(String),
    #[error(transparent)]
    Repo(RepoError),
}

/// Removes the note with this id, when it is `user`'s; another person's is
/// `NotFound`, as a missing one is, and stays as it was. While other rows point at it the
/// database refuses, and that is `InUse`.
pub async fn delete_note(
    note_repo: &dyn NoteRepo,
    user: &UserId,
    id: &NoteId,
) -> Result<(), DeleteNoteError> {
    match note_repo.delete(user, id).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(DeleteNoteError::NotFound),
        Err(RepoError::InUse(why)) => Err(DeleteNoteError::InUse(why)),
        Err(error) => Err(DeleteNoteError::Repo(error)),
    }
}

#[cfg(test)]
#[path = "delete_note_test.rs"]
mod tests;
