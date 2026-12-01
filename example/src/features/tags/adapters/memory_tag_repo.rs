//! Tags kept in memory, for the tests of use cases: the promises of `TagRepo`
//! (every tag is everyone's), with no database. It sees no other
//! aggregate, so a delete is never refused as `RepoError::InUse` here, as it is in SQLite while
//! another aggregate's rows point at the tag.
#![cfg(test)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;

use crate::features::tags::adapters::tag_rows::{TagRows, full_sample, to_rows};
use crate::features::tags::domain::tag::Tag;
use crate::features::tags::domain::tag::TagId;
use crate::features::tags::ports::tag_repo::TagRepo;
use crate::shared::repo::RepoError;

/// The tags a test saved, whole, in the order they were saved.
#[derive(Default)]
pub struct MemoryTagRepo {
    kept: Mutex<Vec<Tag>>,
}

impl MemoryTagRepo {
    /// The kept tags, locked. A test that panicked while holding the lock left them
    /// half-changed, which is a storage failure here.
    fn kept(&self) -> Result<MutexGuard<'_, Vec<Tag>>, RepoError> {
        self.kept
            .lock()
            .map_err(|_| RepoError::Storage("a test panicked while holding the lock".to_string()))
    }

    /// Keeps a new `full_sample` and gives it back: the tag a
    /// use case's test starts from. Its references are fresh ids with nothing kept behind them, so
    /// a test that needs one to be the person's keeps that one itself.
    ///
    /// Example: `let stored = repo.keep_a_sample();` then `repo.find(&stored.id())` finds it.
    pub fn keep_a_sample(&self) -> Tag {
        let sample = full_sample();
        // A lock a panicking test left behind still holds every kept value, so a helper goes on.
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(sample.clone());
        sample
    }
}

#[async_trait]
impl TagRepo for MemoryTagRepo {
    async fn find(&self, id: &TagId) -> Result<Option<Tag>, RepoError> {
        let kept = self.kept()?;
        Ok(kept.iter().find(|stored| stored.id() == *id).cloned())
    }

    async fn list(&self) -> Result<Vec<Tag>, RepoError> {
        let mut found = self.kept()?.clone();
        found.sort_by_key(|stored| std::cmp::Reverse(stored.id()));
        Ok(found)
    }

    async fn save(&self, tag: &Tag) -> Result<(), RepoError> {
        let mut kept = self.kept()?;
        if parts_kept_elsewhere(&kept, tag) {
            return Err(RepoError::Conflict(vec!["id".to_string()]));
        }
        kept.retain(|stored| stored.id() != tag.id());
        kept.push(tag.clone());
        Ok(())
    }

    async fn delete(&self, id: &TagId) -> Result<bool, RepoError> {
        let mut kept = self.kept()?;
        let before = kept.len();
        kept.retain(|stored| stored.id() != *id);
        Ok(kept.len() < before)
    }
}

/// Whether a part with an id of its own is in another kept tag: SQLite keeps each such
/// id once in its table, across every tag, so a save that moves a part must save the
/// one it leaves first. Parts with no id of their own get fresh keys and never clash.
fn parts_kept_elsewhere(kept: &[Tag], tag: &Tag) -> bool {
    let ids = own_part_ids(tag);
    kept.iter()
        .filter(|stored| stored.id() != tag.id())
        .any(|stored| own_part_ids(stored).iter().any(|id| ids.contains(id)))
}

/// The ids of the parts of one tag that have ids of their own, each with its table:
/// `items 0192…`.
pub fn own_part_ids(tag: &Tag) -> Vec<String> {
    let TagRows { tags: _ } = to_rows(tag);
    std::iter::empty::<String>().collect()
}

#[path = "memory_tag_repo_test.rs"]
mod tests;
