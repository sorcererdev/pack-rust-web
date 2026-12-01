//! Todo lists kept in memory, for the tests of use cases: the promises of `TodoListRepo`
//! (each person reaches only their own), with no database. It sees no other
//! aggregate, so a delete is never refused as `RepoError::InUse` here, as it is in SQLite while
//! another aggregate's rows point at the todo list.
#![cfg(test)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::adapters::todo_list_rows::{TodoListRows, full_sample, to_rows};
use crate::features::todos::domain::todo_list::TodoList;
use crate::features::todos::domain::todo_list::TodoListId;
use crate::features::todos::ports::todo_list_repo::TodoListRepo;
use crate::shared::repo::RepoError;

/// The todo lists a test saved, whole, in the order they were saved.
#[derive(Default)]
pub struct MemoryTodoListRepo {
    kept: Mutex<Vec<TodoList>>,
}

impl MemoryTodoListRepo {
    /// The kept todo lists, locked. A test that panicked while holding the lock left them
    /// half-changed, which is a storage failure here.
    fn kept(&self) -> Result<MutexGuard<'_, Vec<TodoList>>, RepoError> {
        self.kept
            .lock()
            .map_err(|_| RepoError::Storage("a test panicked while holding the lock".to_string()))
    }

    /// Keeps a new `full_sample` of `owner`'s and gives it back: the todo list a
    /// use case's test starts from. Its references are fresh ids with nothing kept behind them, so
    /// a test that needs one to be the person's keeps that one itself.
    ///
    /// Example: `let stored = repo.keep_a_sample(owner);` then `repo.find(&owner, &stored.id())` finds it.
    pub fn keep_a_sample(&self, owner: UserId) -> TodoList {
        let sample = full_sample(
            owner,
            crate::features::tags::domain::tag::TagId::new(),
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
impl TodoListRepo for MemoryTodoListRepo {
    async fn find(&self, owner: &UserId, id: &TodoListId) -> Result<Option<TodoList>, RepoError> {
        let kept = self.kept()?;
        Ok(kept
            .iter()
            .find(|stored| stored.id() == *id && stored.owner() == *owner)
            .cloned())
    }

    async fn list(&self, owner: &UserId) -> Result<Vec<TodoList>, RepoError> {
        let mut found: Vec<TodoList> = self
            .kept()?
            .iter()
            .filter(|stored| stored.owner() == *owner)
            .cloned()
            .collect();
        found.sort_by_key(|stored| std::cmp::Reverse(stored.id()));
        Ok(found)
    }

    async fn save(&self, todo_list: &TodoList) -> Result<(), RepoError> {
        let mut kept = self.kept()?;
        let taken_by_another = kept
            .iter()
            .any(|stored| stored.id() == todo_list.id() && stored.owner() != todo_list.owner());
        if taken_by_another {
            return Err(RepoError::Conflict(vec![
                "id".to_string(),
                "owner_id".to_string(),
            ]));
        }
        if parts_kept_elsewhere(&kept, todo_list) {
            return Err(RepoError::Conflict(vec!["id".to_string()]));
        }
        kept.retain(|stored| stored.id() != todo_list.id());
        kept.push(todo_list.clone());
        Ok(())
    }

    async fn delete(&self, owner: &UserId, id: &TodoListId) -> Result<bool, RepoError> {
        let mut kept = self.kept()?;
        let before = kept.len();
        kept.retain(|stored| !(stored.id() == *id && stored.owner() == *owner));
        Ok(kept.len() < before)
    }
}

/// Whether a part with an id of its own is in another kept todo list: SQLite keeps each such
/// id once in its table, across every todo list, so a save that moves a part must save the
/// one it leaves first. Parts with no id of their own get fresh keys and never clash.
fn parts_kept_elsewhere(kept: &[TodoList], todo_list: &TodoList) -> bool {
    let ids = own_part_ids(todo_list);
    kept.iter()
        .filter(|stored| stored.id() != todo_list.id())
        .any(|stored| own_part_ids(stored).iter().any(|id| ids.contains(id)))
}

/// The ids of the parts of one todo list that have ids of their own, each with its table:
/// `items 0192…`.
pub fn own_part_ids(todo_list: &TodoList) -> Vec<String> {
    let TodoListRows {
        todo_lists: _,
        items,
        estimates: _,
        item_labels: _,
        steps: _,
    } = to_rows(todo_list);
    std::iter::empty::<String>()
        .chain(items.iter().map(|row| format!("items {}", row.id)))
        .collect()
}

#[path = "memory_todo_list_repo_test.rs"]
mod tests;
