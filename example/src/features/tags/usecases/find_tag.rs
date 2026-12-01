//! A query: one tag, whole.

use crate::features::accounts::domain::user::UserId;
use crate::features::tags::domain::tag::Tag;
use crate::features::tags::domain::tag::TagId;
use crate::features::tags::ports::tag_repo::TagRepo;
use crate::shared::repo::RepoError;

#[derive(Debug, thiserror::Error)]
pub enum FindTagError {
    /// There is no tag with this id.
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// The tag with this id.
pub async fn find_tag(
    tag_repo: &dyn TagRepo,
    _user: &UserId,
    id: &TagId,
) -> Result<Tag, FindTagError> {
    tag_repo.find(id).await?.ok_or(FindTagError::NotFound)
}

#[cfg(test)]
#[path = "find_tag_test.rs"]
mod tests;
