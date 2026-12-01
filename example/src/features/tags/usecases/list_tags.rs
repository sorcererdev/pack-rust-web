//! A query: every tag, newest first.

use crate::features::accounts::domain::user::UserId;
use crate::features::tags::domain::tag::Tag;
use crate::features::tags::ports::tag_repo::TagRepo;
use crate::shared::repo::RepoError;

/// Every tag: a shared tag is everyone's. Newest first.
pub async fn list_tags(tag_repo: &dyn TagRepo, _user: &UserId) -> Result<Vec<Tag>, RepoError> {
    tag_repo.list().await
}

/// How a person tells one tag from another in a list or a `<select>`: its first text
/// field, or its id when it has none.
///
/// Example: a tag named `Home` is labelled `Home`; a tag with no text is labelled by its id.
pub fn label(tag: &Tag) -> String {
    std::iter::empty::<String>()
        .chain(std::iter::once(tag.name().to_string()))
        .next()
        .unwrap_or_else(|| tag.id().to_string())
}

#[cfg(test)]
#[path = "list_tags_test.rs"]
mod tests;
