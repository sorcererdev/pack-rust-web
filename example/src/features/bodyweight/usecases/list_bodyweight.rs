//! Lists a person's bodyweight, newest first, a page at a time.

use crate::features::accounts::domain::user::UserId;
use crate::features::bodyweight::domain::weigh_in::WeighIn;
use crate::features::bodyweight::ports::weigh_in_repo::WeighInRepo;
use crate::shared::paging::{Listing, PageNumber};
use crate::shared::repo::RepoError;

/// How many bodyweight a page shows.
pub const PAGE_SIZE: u32 = 50;

#[derive(Debug, thiserror::Error)]
pub enum ListBodyweightError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Page `page` of `user`'s bodyweight, newest first, and whether another page follows.
///
/// Example: with 50 a page and 120 bodyweight, page 3 holds the oldest 20 and has no next
/// page.
pub async fn list_bodyweight(
    weigh_in_repo: &dyn WeighInRepo,
    user: &UserId,
    page: PageNumber,
) -> Result<Listing<WeighIn>, ListBodyweightError> {
    // One row more than a page says whether a next page exists.
    let rows = weigh_in_repo
        .list(user, PAGE_SIZE + 1, page.offset(PAGE_SIZE))
        .await?;
    Ok(Listing::of(rows, page, PAGE_SIZE))
}

#[cfg(test)]
#[path = "list_bodyweight_test.rs"]
mod tests;
