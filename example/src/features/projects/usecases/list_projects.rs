//! Lists a person's projects, newest first, a page at a time.

use crate::features::accounts::domain::user::UserId;
use crate::features::projects::domain::project::Project;
use crate::features::projects::ports::project_repo::ProjectRepo;
use crate::shared::paging::{Listing, PageNumber};
use crate::shared::repo::RepoError;

/// How many projects a page shows.
pub const PAGE_SIZE: u32 = 50;

#[derive(Debug, thiserror::Error)]
pub enum ListProjectsError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Page `page` of `user`'s projects, newest first, and whether another page follows.
///
/// Example: with 50 a page and 120 projects, page 3 holds the oldest 20 and has no next
/// page.
pub async fn list_projects(
    project_repo: &dyn ProjectRepo,
    user: &UserId,
    page: PageNumber,
) -> Result<Listing<Project>, ListProjectsError> {
    // One row more than a page says whether a next page exists.
    let rows = project_repo
        .list(user, PAGE_SIZE + 1, page.offset(PAGE_SIZE))
        .await?;
    Ok(Listing::of(rows, page, PAGE_SIZE))
}

#[cfg(test)]
#[path = "list_projects_test.rs"]
mod tests;
