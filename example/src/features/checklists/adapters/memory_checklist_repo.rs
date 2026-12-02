//! Checklists kept in memory, for the tests of use cases: the promises of `ChecklistRepo`
//! (every checklist is everyone's), with no database. It sees no other
//! aggregate, so a delete is never refused as `RepoError::InUse` here, as it is in SQLite while
//! another aggregate's rows point at the checklist.
#![cfg(test)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;

use crate::features::checklists::adapters::checklist_rows::{ChecklistRows, full_sample, to_rows};
use crate::features::checklists::domain::checklist::Checklist;
use crate::features::checklists::domain::checklist::ChecklistId;
use crate::features::checklists::ports::checklist_repo::ChecklistRepo;
use crate::shared::repo::RepoError;

/// The checklists a test saved, whole, in the order they were saved.
#[derive(Default)]
pub struct MemoryChecklistRepo {
    kept: Mutex<Vec<Checklist>>,
}

impl MemoryChecklistRepo {
    /// The kept checklists, locked. A test that panicked while holding the lock left them
    /// half-changed, which is a storage failure here.
    fn kept(&self) -> Result<MutexGuard<'_, Vec<Checklist>>, RepoError> {
        self.kept
            .lock()
            .map_err(|_| RepoError::Storage("a test panicked while holding the lock".to_string()))
    }

    /// Keeps a new `full_sample` and gives it back: the checklist a
    /// use case's test starts from. Its references are fresh ids with nothing kept behind them, so
    /// a test that needs one to be the person's keeps that one itself.
    ///
    /// Example: `let stored = repo.keep_a_sample();` then `repo.find(&stored.id)` finds it.
    pub fn keep_a_sample(&self) -> Checklist {
        let sample = full_sample(
            crate::features::tags::domain::tag::TagId::new(),
            crate::features::tags::domain::tag::TagId::new(),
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
impl ChecklistRepo for MemoryChecklistRepo {
    async fn find(&self, id: &ChecklistId) -> Result<Option<Checklist>, RepoError> {
        let kept = self.kept()?;
        Ok(kept.iter().find(|stored| stored.id == *id).cloned())
    }

    async fn list(&self) -> Result<Vec<Checklist>, RepoError> {
        let mut found = self.kept()?.clone();
        found.sort_by_key(|stored| std::cmp::Reverse(stored.id));
        Ok(found)
    }

    async fn save(&self, checklist: &Checklist) -> Result<(), RepoError> {
        let mut kept = self.kept()?;
        if parts_kept_elsewhere(&kept, checklist) {
            return Err(RepoError::Conflict(vec!["id".to_string()]));
        }
        kept.retain(|stored| stored.id != checklist.id);
        kept.push(checklist.clone());
        Ok(())
    }

    async fn delete(&self, id: &ChecklistId) -> Result<bool, RepoError> {
        let mut kept = self.kept()?;
        let before = kept.len();
        kept.retain(|stored| stored.id != *id);
        Ok(kept.len() < before)
    }
}

/// Whether a part with an id of its own is in another kept checklist: SQLite keeps each such
/// id once in its table, across every checklist, so a save that moves a part must save the
/// one it leaves first. Parts with no id of their own get fresh keys and never clash.
fn parts_kept_elsewhere(kept: &[Checklist], checklist: &Checklist) -> bool {
    let ids = own_part_ids(checklist);
    kept.iter()
        .filter(|stored| stored.id != checklist.id)
        .any(|stored| own_part_ids(stored).iter().any(|id| ids.contains(id)))
}

/// The ids of the parts of one checklist that have ids of their own, each with its table:
/// `items 0192…`.
pub fn own_part_ids(checklist: &Checklist) -> Vec<String> {
    let ChecklistRows {
        checklists: _,
        sections,
        section_keywords: _,
        actions: _,
    } = to_rows(checklist);
    std::iter::empty::<String>()
        .chain(sections.iter().map(|row| format!("sections {}", row.id)))
        .collect()
}

#[path = "memory_checklist_repo_test.rs"]
mod tests;
