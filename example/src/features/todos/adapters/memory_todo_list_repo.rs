//! Todo lists kept in memory, for the tests of use cases: the promises of `TodoListRepo`
//! (each person reaches only their own), with no database.
#![cfg(test)]

use std::sync::{Mutex, MutexGuard};

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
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

#[path = "memory_todo_list_repo_test.rs"]
mod tests;
