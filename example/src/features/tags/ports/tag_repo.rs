//! Where tags are kept: the port a use case reads and writes them through.

use async_trait::async_trait;

use crate::features::tags::domain::tag::Tag;
use crate::features::tags::domain::tag::TagId;
use crate::shared::repo::RepoError;

/// Every tags, whole: the root with all its parts. Tag is shared, so every person
/// reads the same ones. `SqliteTagRepo` keeps them in SQLite and `MemoryTagRepo` in
/// memory, for the tests of use cases; a use case takes it as `&dyn TagRepo`.
#[async_trait]
pub trait TagRepo: Send + Sync {
    /// The tag with this id; `None` when there is none.
    async fn find(&self, id: &TagId) -> Result<Option<Tag>, RepoError>;

    /// Every tags, newest first (by id, which grows with time).
    async fn list(&self) -> Result<Vec<Tag>, RepoError>;

    /// Keeps the tag as it is now: a new one is added, a stored one is replaced
    /// whole, its parts included. Nothing is kept when any part fails: `RepoError::Conflict`
    /// naming `id` when a part with its own id is still in another tag (save the one
    /// it leaves first).
    async fn save(&self, tag: &Tag) -> Result<(), RepoError>;

    /// Removes the tag with this id and all its parts; `false` when there was none,
    /// and `RepoError::InUse` while another aggregate's rows point at it.
    async fn delete(&self, id: &TagId) -> Result<bool, RepoError>;
}
