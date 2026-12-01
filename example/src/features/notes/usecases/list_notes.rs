//! A query: the person's notes, newest first.

use crate::features::accounts::domain::user::UserId;
use crate::features::notes::domain::note::Note;
use crate::features::notes::ports::note_repo::NoteRepo;
use crate::shared::repo::RepoError;

/// `user`'s notes, and no one else's. Newest first.
pub async fn list_notes(note_repo: &dyn NoteRepo, user: &UserId) -> Result<Vec<Note>, RepoError> {
    note_repo.list(user).await
}

/// How a person tells one note from another in a list or a `<select>`: its first text
/// field, or its id when it has none.
///
/// Example: a tag named `Home` is labelled `Home`; a note with no text is labelled by its id.
pub fn label(note: &Note) -> String {
    std::iter::empty::<String>()
        .chain(std::iter::once(note.text().to_string()))
        .next()
        .unwrap_or_else(|| note.id().to_string())
}

#[cfg(test)]
#[path = "list_notes_test.rs"]
mod tests;
