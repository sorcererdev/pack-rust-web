//! Where a person's projects are kept.

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::project::Project;
use crate::features::projects::domain::project::ProjectId;
use crate::shared::repo::RepoError;

/// A person's projects: every method reads or writes the rows of one user only.
/// `SqliteProjectRepo` keeps them in SQLite; a use case takes it as `&dyn ProjectRepo`.
#[async_trait]
pub trait ProjectRepo: Send + Sync {
    /// The user's projects, newest first: at most `limit` of them, after skipping
    /// `offset`.
    async fn list(&self, user: &UserId, limit: u32, offset: u32)
    -> Result<Vec<Project>, RepoError>;

    /// The user's project with this id; `None` when there is none, or it is another
    /// person's.
    async fn get(&self, user: &UserId, id: ProjectId) -> Result<Option<Project>, RepoError>;

    /// Keeps a new project of the user's.
    async fn insert(&self, user: &UserId, project: &Project) -> Result<(), RepoError>;

    /// Writes the project's fields over the stored row; `false` when the user has no
    /// row with its id (nothing is written).
    async fn update(&self, user: &UserId, project: &Project) -> Result<bool, RepoError>;

    /// Removes the user's project with this id; `false` when there was none.
    async fn delete(&self, user: &UserId, id: ProjectId) -> Result<bool, RepoError>;
}
