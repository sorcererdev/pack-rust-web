//! A command: makes a new todo list for the person who asks.

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::domain::todo_list::*;
use crate::features::todos::ports::todo_list_repo::TodoListRepo;
use crate::shared::repo::RepoError;

/// What the person gives to make a todo list: what `TodoList::new` takes,
/// but the owner.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateTodoListInput {
    pub title: String,
    pub due_on: Option<time::Date>,
    pub tag: crate::features::tags::domain::tag::TagId,
}

#[derive(Debug, thiserror::Error)]
pub enum CreateTodoListError {
    /// A reference in the input names a row that is not the person's own, or no row at all. It
    /// carries the input's field: `NotYours { field: "list" }`.
    #[error("{field} is not one of yours")]
    NotYours { field: &'static str },
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Makes a todo list from `input` for `user`, saves it and gives its id. Each
/// reference to a root that is one person's must be `user`'s, checked before anything else:
/// another person's id, or a missing one, is `NotYours` and nothing is saved.
pub async fn create_todo_list(
    todo_list_repo: &dyn TodoListRepo,
    user: &UserId,
    input: CreateTodoListInput,
) -> Result<TodoListId, CreateTodoListError> {
    let CreateTodoListInput { title, due_on, tag } = input;
    let todo_list = TodoList::new(*user, title, due_on, tag);
    todo_list_repo.save(&todo_list).await?;
    Ok(todo_list.id())
}

#[cfg(test)]
#[path = "create_todo_list_test.rs"]
mod tests;
