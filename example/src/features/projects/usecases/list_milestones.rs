//! Lists a person's milestones, newest first, a page at a time.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::milestone::Milestone;
use crate::features::projects::ports::milestone_repo::MilestoneRepo;
use crate::shared::paging::{Listing, PageNumber};
use crate::shared::repo::RepoError;

/// How many milestones a page shows.
pub const PAGE_SIZE: u32 = 50;

#[derive(Debug, thiserror::Error)]
pub enum ListMilestonesError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Page `page` of `user`'s milestones, newest first, and whether another page follows.
///
/// Example: with 50 a page and 120 milestones, page 3 holds the oldest 20 and has no next
/// page.
pub async fn list_milestones(
    milestone_repo: &dyn MilestoneRepo,
    user: &UserId,
    page: PageNumber,
) -> Result<Listing<Milestone>, ListMilestonesError> {
    // One row more than a page says whether a next page exists.
    let rows = milestone_repo
        .list(user, PAGE_SIZE + 1, page.offset(PAGE_SIZE))
        .await?;
    Ok(Listing::of(rows, page, PAGE_SIZE))
}

#[cfg(test)]
#[path = "list_milestones_test.rs"]
mod tests;
