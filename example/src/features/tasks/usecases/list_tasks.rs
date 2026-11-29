//! Lists a person's tasks, newest first, a page at a time.

use crate::features::accounts::domain::user::UserId;
use crate::features::tasks::domain::task::Task;
use crate::features::tasks::ports::task_repo::TaskRepo;
use crate::shared::paging::{Listing, PageNumber};
use crate::shared::repo::RepoError;

/// How many tasks a page shows.
pub const PAGE_SIZE: u32 = 50;

#[derive(Debug, thiserror::Error)]
pub enum ListTasksError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Page `page` of `user`'s tasks, newest first, and whether another page follows.
///
/// Example: with 50 a page and 120 tasks, page 3 holds the oldest 20 and has no next
/// page.
pub async fn list_tasks(
    task_repo: &dyn TaskRepo,
    user: &UserId,
    page: PageNumber,
) -> Result<Listing<Task>, ListTasksError> {
    // One row more than a page says whether a next page exists.
    let rows = task_repo
        .list(user, PAGE_SIZE + 1, page.offset(PAGE_SIZE))
        .await?;
    Ok(Listing::of(rows, page, PAGE_SIZE))
}

#[cfg(test)]
#[path = "list_tasks_test.rs"]
mod tests;
