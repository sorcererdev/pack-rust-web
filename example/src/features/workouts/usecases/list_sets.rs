//! Lists a person's sets, newest first, a page at a time.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::set::Set;
use crate::features::workouts::ports::set_repo::SetRepo;
use crate::shared::paging::{Listing, PageNumber};
use crate::shared::repo::RepoError;

/// How many sets a page shows.
pub const PAGE_SIZE: u32 = 50;

#[derive(Debug, thiserror::Error)]
pub enum ListSetsError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Page `page` of `user`'s sets, newest first, and whether another page follows.
///
/// Example: with 50 a page and 120 sets, page 3 holds the oldest 20 and has no next
/// page.
pub async fn list_sets(
    set_repo: &dyn SetRepo,
    user: &UserId,
    page: PageNumber,
) -> Result<Listing<Set>, ListSetsError> {
    // One row more than a page says whether a next page exists.
    let rows = set_repo
        .list(user, PAGE_SIZE + 1, page.offset(PAGE_SIZE))
        .await?;
    Ok(Listing::of(rows, page, PAGE_SIZE))
}

#[cfg(test)]
#[path = "list_sets_test.rs"]
mod tests;
