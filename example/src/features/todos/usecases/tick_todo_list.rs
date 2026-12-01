//! A command: `tick` on one of the person's todo lists, saved whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::domain::todo_list::*;
use crate::features::todos::ports::todo_list_repo::TodoListRepo;
use crate::shared::repo::RepoError;

/// What the person gives `TodoList::tick`.
#[derive(Debug, Clone, PartialEq)]
pub struct TickTodoListInput {
    pub item: ItemId,
}

#[derive(Debug, thiserror::Error)]
pub enum TickTodoListError {
    /// There is no todo list with this id, or it is another person's.
    #[error("not found")]
    NotFound,
    /// A reference in the input names a row that is not the person's own, or no row at all. It
    /// carries the input's field: `NotYours { field: "list" }`.
    #[error("{field} is not one of yours")]
    NotYours { field: &'static str },
    /// The todo list refused; nothing was saved.
    #[error("refused: {0:?}")]
    Refused(TodoListError),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Calls `tick` on the todo list with this id, when it is `user`'s, and
/// saves the whole todo list. Each reference in the input to a root that is one person's
/// must be `user`'s, checked first (`NotYours`). Another person's
/// todo list is `NotFound`, as a missing one is. A refusal saves nothing.
pub async fn tick_todo_list(
    todo_list_repo: &dyn TodoListRepo,
    user: &UserId,
    id: &TodoListId,
    input: TickTodoListInput,
) -> Result<(), TickTodoListError> {
    let TickTodoListInput { item } = input;
    let mut todo_list = todo_list_repo
        .find(user, id)
        .await?
        .ok_or(TickTodoListError::NotFound)?;
    todo_list.tick(item).map_err(TickTodoListError::Refused)?;
    todo_list_repo.save(&todo_list).await?;
    Ok(())
}

#[cfg(test)]
#[path = "tick_todo_list_test.rs"]
mod tests;
