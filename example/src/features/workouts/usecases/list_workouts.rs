//! Lists a person's workouts, newest first, a page at a time.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::paging::{Listing, PageNumber};
use crate::shared::repo::RepoError;

/// How many workouts a page shows.
pub const PAGE_SIZE: u32 = 50;

#[derive(Debug, thiserror::Error)]
pub enum ListWorkoutsError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Page `page` of `user`'s workouts, newest first, and whether another page follows.
///
/// Example: with 50 a page and 120 workouts, page 3 holds the oldest 20 and has no next
/// page.
pub async fn list_workouts(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
    page: PageNumber,
) -> Result<Listing<Workout>, ListWorkoutsError> {
    // One row more than a page says whether a next page exists.
    let rows = workout_repo
        .list(user, PAGE_SIZE + 1, page.offset(PAGE_SIZE))
        .await?;
    Ok(Listing::of(rows, page, PAGE_SIZE))
}

#[cfg(test)]
#[path = "list_workouts_test.rs"]
mod tests;
