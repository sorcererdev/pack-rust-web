//! Where todo lists are kept: the port a use case reads and writes them through.

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::domain::todo_list::TodoList;
use crate::features::todos::domain::todo_list::TodoListId;
use crate::shared::repo::RepoError;

/// A person's todo lists, whole: the root with all its parts. Every method reads or writes
/// one owner's only. `SqliteTodoListRepo` keeps them in SQLite and `MemoryTodoListRepo` in
/// memory, for the tests of use cases; a use case takes it as `&dyn TodoListRepo`.
#[async_trait]
pub trait TodoListRepo: Send + Sync {
    /// The owner's todo list with this id; `None` when there is none, or it is another
    /// person's.
    async fn find(&self, owner: &UserId, id: &TodoListId) -> Result<Option<TodoList>, RepoError>;

    /// The owner's todo lists, newest first (by id, which grows with time).
    async fn list(&self, owner: &UserId) -> Result<Vec<TodoList>, RepoError>;

    /// Keeps the todo list as it is now, for its owner: a new one is added, a stored one is
    /// replaced whole, its parts included. Nothing is kept when any part fails:
    /// `RepoError::Conflict` naming the key and the owner column when its id is another person's,
    /// and naming `id` when a part with its own id is still in another todo list (save the
    /// one it leaves first). A reference is not checked against the owner: the use case that
    /// takes an id from a person checks it is theirs.
    async fn save(&self, todo_list: &TodoList) -> Result<(), RepoError>;

    /// Removes the owner's todo list with this id and all its parts; `false` when the
    /// owner has none with this id, and `RepoError::InUse` while another aggregate's rows point
    /// at it.
    async fn delete(&self, owner: &UserId, id: &TodoListId) -> Result<bool, RepoError>;
}
