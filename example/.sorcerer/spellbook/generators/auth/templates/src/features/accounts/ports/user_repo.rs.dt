//! Where users are kept.

use async_trait::async_trait;

use crate::features::accounts::domain::email::Email;
use crate::features::accounts::domain::user::{User, UserId};
use crate::shared::repo::RepoError;

/// Users, by id and by email. An email belongs to one user: inserting a second user with it is
/// `RepoError::Conflict`, naming the `email` column.
#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn insert(&self, user: &User) -> Result<(), RepoError>;
    async fn find(&self, id: &UserId) -> Result<Option<User>, RepoError>;
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, RepoError>;
}
