//! A query: the person's todo lists, newest first.

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::domain::todo_list::TodoList;
use crate::features::todos::ports::todo_list_repo::TodoListRepo;
use crate::shared::repo::RepoError;

/// `user`'s todo lists, and no one else's. Newest first.
pub async fn list_todo_lists(
    todo_list_repo: &dyn TodoListRepo,
    user: &UserId,
) -> Result<Vec<TodoList>, RepoError> {
    todo_list_repo.list(user).await
}

#[cfg(test)]
#[path = "list_todo_lists_test.rs"]
mod tests;
