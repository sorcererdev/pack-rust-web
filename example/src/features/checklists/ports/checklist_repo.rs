//! Where checklists are kept: the port a use case reads and writes them through.

use async_trait::async_trait;

use crate::features::checklists::domain::checklist::Checklist;
use crate::features::checklists::domain::checklist::ChecklistId;
use crate::shared::repo::RepoError;

/// Every checklists, whole: the root with all its parts. Checklist is shared, so every person
/// reads the same ones. `SqliteChecklistRepo` keeps them in SQLite and `MemoryChecklistRepo` in
/// memory, for the tests of use cases; a use case takes it as `&dyn ChecklistRepo`.
#[async_trait]
pub trait ChecklistRepo: Send + Sync {
    /// The checklist with this id; `None` when there is none.
    async fn find(&self, id: &ChecklistId) -> Result<Option<Checklist>, RepoError>;

    /// Every checklists, newest first (by id, which grows with time).
    async fn list(&self) -> Result<Vec<Checklist>, RepoError>;

    /// Keeps the checklist as it is now: a new one is added, a stored one is replaced
    /// whole, its parts included. Nothing is kept when any part fails: `RepoError::Conflict`
    /// naming `id` when a part with its own id is still in another checklist (save the one
    /// it leaves first).
    async fn save(&self, checklist: &Checklist) -> Result<(), RepoError>;

    /// Removes the checklist with this id and all its parts; `false` when there was none,
    /// and `RepoError::InUse` while another aggregate's rows point at it.
    async fn delete(&self, id: &ChecklistId) -> Result<bool, RepoError>;
}
