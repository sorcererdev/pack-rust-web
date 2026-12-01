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

/// How a person tells one todo list from another in a list or a `<select>`: its first text
/// field, or its id when it has none.
///
/// Example: a tag named `Home` is labelled `Home`; a todo list with no text is labelled by its id.
pub fn label(todo_list: &TodoList) -> String {
    std::iter::empty::<String>()
        .chain(std::iter::once(todo_list.title().to_string()))
        .next()
        .unwrap_or_else(|| todo_list.id().to_string())
}

#[cfg(test)]
#[path = "list_todo_lists_test.rs"]
mod tests;
