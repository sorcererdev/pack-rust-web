//! Lists a person's exercises, newest first, a page at a time.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::paging::{Listing, PageNumber};
use crate::shared::repo::RepoError;

/// How many exercises a page shows.
pub const PAGE_SIZE: u32 = 50;

#[derive(Debug, thiserror::Error)]
pub enum ListExercisesError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

/// Page `page` of `user`'s exercises, newest first, and whether another page follows.
///
/// Example: with 50 a page and 120 exercises, page 3 holds the oldest 20 and has no next
/// page.
pub async fn list_exercises(
    exercise_repo: &dyn ExerciseRepo,
    user: &UserId,
    page: PageNumber,
) -> Result<Listing<Exercise>, ListExercisesError> {
    // One row more than a page says whether a next page exists.
    let rows = exercise_repo
        .list(user, PAGE_SIZE + 1, page.offset(PAGE_SIZE))
        .await?;
    Ok(Listing::of(rows, page, PAGE_SIZE))
}

#[cfg(test)]
#[path = "list_exercises_test.rs"]
mod tests;
