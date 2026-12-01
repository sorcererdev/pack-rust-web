//! A query: every tag, newest first.

use crate::features::accounts::domain::user::UserId;
use crate::features::tags::domain::tag::Tag;
use crate::features::tags::ports::tag_repo::TagRepo;
use crate::shared::repo::RepoError;

/// Every tag: a shared tag is everyone's. Newest first.
pub async fn list_tags(tag_repo: &dyn TagRepo, _user: &UserId) -> Result<Vec<Tag>, RepoError> {
    tag_repo.list().await
}

#[cfg(test)]
#[path = "list_tags_test.rs"]
mod tests;
