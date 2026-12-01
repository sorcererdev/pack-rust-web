//! A query: the person's notes, newest first.

use crate::features::accounts::domain::user::UserId;
use crate::features::notes::domain::note::Note;
use crate::features::notes::ports::note_repo::NoteRepo;
use crate::shared::repo::RepoError;

/// `user`'s notes, and no one else's. Newest first.
pub async fn list_notes(note_repo: &dyn NoteRepo, user: &UserId) -> Result<Vec<Note>, RepoError> {
    note_repo.list(user).await
}

#[cfg(test)]
#[path = "list_notes_test.rs"]
mod tests;
