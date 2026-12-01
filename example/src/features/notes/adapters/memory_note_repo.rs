//! Notes kept in memory, for the tests of use cases: the promises of `NoteRepo`
//! (each person reaches only their own), with no database. It sees no other
//! aggregate, so a delete is never refused as `RepoError::InUse` here, as it is in SQLite while
//! another aggregate's rows point at the note.
#![cfg(test)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::notes::adapters::note_rows::{NoteRows, full_sample, to_rows};
use crate::features::notes::domain::note::Note;
use crate::features::notes::domain::note::NoteId;
use crate::features::notes::ports::note_repo::NoteRepo;
use crate::shared::repo::RepoError;

/// The notes a test saved, whole, in the order they were saved.
#[derive(Default)]
pub struct MemoryNoteRepo {
    kept: Mutex<Vec<Note>>,
}

impl MemoryNoteRepo {
    /// The kept notes, locked. A test that panicked while holding the lock left them
    /// half-changed, which is a storage failure here.
    fn kept(&self) -> Result<MutexGuard<'_, Vec<Note>>, RepoError> {
        self.kept
            .lock()
            .map_err(|_| RepoError::Storage("a test panicked while holding the lock".to_string()))
    }

    /// Keeps a new `full_sample` of `owner`'s and gives it back: the note a
    /// use case's test starts from. Its references are fresh ids with nothing kept behind them, so
    /// a test that needs one to be the person's keeps that one itself.
    ///
    /// Example: `let stored = repo.keep_a_sample(owner);` then `repo.find(&owner, &stored.id())` finds it.
    pub fn keep_a_sample(&self, owner: UserId) -> Note {
        let sample = full_sample(
            owner,
            crate::features::todos::domain::todo_list::TodoListId::new(),
        );
        // A lock a panicking test left behind still holds every kept value, so a helper goes on.
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(sample.clone());
        sample
    }
}

#[async_trait]
impl NoteRepo for MemoryNoteRepo {
    async fn find(&self, owner: &UserId, id: &NoteId) -> Result<Option<Note>, RepoError> {
        let kept = self.kept()?;
        Ok(kept
            .iter()
            .find(|stored| stored.id() == *id && stored.owner() == *owner)
            .cloned())
    }

    async fn list(&self, owner: &UserId) -> Result<Vec<Note>, RepoError> {
        let mut found: Vec<Note> = self
            .kept()?
            .iter()
            .filter(|stored| stored.owner() == *owner)
            .cloned()
            .collect();
        found.sort_by_key(|stored| std::cmp::Reverse(stored.id()));
        Ok(found)
    }

    async fn save(&self, note: &Note) -> Result<(), RepoError> {
        let mut kept = self.kept()?;
        let taken_by_another = kept
            .iter()
            .any(|stored| stored.id() == note.id() && stored.owner() != note.owner());
        if taken_by_another {
            return Err(RepoError::Conflict(vec![
                "id".to_string(),
                "owner_id".to_string(),
            ]));
        }
        if parts_kept_elsewhere(&kept, note) {
            return Err(RepoError::Conflict(vec!["id".to_string()]));
        }
        kept.retain(|stored| stored.id() != note.id());
        kept.push(note.clone());
        Ok(())
    }

    async fn delete(&self, owner: &UserId, id: &NoteId) -> Result<bool, RepoError> {
        let mut kept = self.kept()?;
        let before = kept.len();
        kept.retain(|stored| !(stored.id() == *id && stored.owner() == *owner));
        Ok(kept.len() < before)
    }
}

/// Whether a part with an id of its own is in another kept note: SQLite keeps each such
/// id once in its table, across every note, so a save that moves a part must save the
/// one it leaves first. Parts with no id of their own get fresh keys and never clash.
fn parts_kept_elsewhere(kept: &[Note], note: &Note) -> bool {
    let ids = own_part_ids(note);
    kept.iter()
        .filter(|stored| stored.id() != note.id())
        .any(|stored| own_part_ids(stored).iter().any(|id| ids.contains(id)))
}

/// The ids of the parts of one note that have ids of their own, each with its table:
/// `items 0192…`.
pub fn own_part_ids(note: &Note) -> Vec<String> {
    let NoteRows { notes: _ } = to_rows(note);
    std::iter::empty::<String>().collect()
}

#[path = "memory_note_repo_test.rs"]
mod tests;
