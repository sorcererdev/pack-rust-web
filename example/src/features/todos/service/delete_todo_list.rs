//! A command: removes one todo list of the person's, with all its parts.

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::domain::todo_list::TodoListId;
use crate::features::todos::ports::todo_list_repo::TodoListRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum DeleteTodoListError {
    /// There is no todo list with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    /// Other rows still point at it (the database's message): it stays.
    #[error("still in use: {0}")]
    InUse(String),
    #[error(transparent)]
    Repo(RepoError),
}

/// Removes the todo list with this id, when it is `user`'s; another person's is
/// `NotFound`, as a missing one is, and stays as it was. While other rows point at it the
/// database refuses, and that is `InUse`.
pub async fn delete_todo_list(
    todo_list_repo: &dyn TodoListRepo,
    user: &UserId,
    id: &TodoListId,
) -> Result<(), DeleteTodoListError> {
    match todo_list_repo.delete(user, id).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(DeleteTodoListError::NotFound),
        Err(RepoError::InUse(why)) => Err(DeleteTodoListError::InUse(why)),
        Err(error) => Err(DeleteTodoListError::Repo(error)),
    }
}

#[cfg(test)]
#[path = "delete_todo_list_test.rs"]
mod tests;
