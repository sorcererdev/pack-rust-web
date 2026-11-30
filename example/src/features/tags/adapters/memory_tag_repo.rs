//! Tags kept in memory, for the tests of use cases: the promises of `TagRepo`
//! (every tag is everyone's), with no database.
#![cfg(test)]

use std::sync::{Mutex, MutexGuard};

use async_trait::async_trait;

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

#[path = "memory_tag_repo_test.rs"]
mod tests;
