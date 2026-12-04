//! A query: one todo list of the person's, whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::domain::todo_list::TodoList;
use crate::features::todos::domain::todo_list::TodoListId;
use crate::features::todos::ports::todo_list_repo::TodoListRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum FindTodoListError {
    /// There is no todo list with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// The todo list with this id, when it is `user`'s; another person's is `NotFound`, as a
/// missing one is.
pub async fn find_todo_list(
    todo_list_repo: &dyn TodoListRepo,
    user: &UserId,
    id: &TodoListId,
) -> Result<TodoList, FindTodoListError> {
    todo_list_repo
        .find(user, id)
        .await?
        .ok_or(FindTodoListError::NotFound)
}

#[cfg(test)]
#[path = "find_todo_list_test.rs"]
mod tests;
