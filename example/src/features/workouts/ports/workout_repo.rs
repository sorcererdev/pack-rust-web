//! Where a person's workouts are kept.

use async_trait::async_trait;

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::shared::repo::RepoError;

/// A person's workouts: every method reads or writes the rows of one user only.
/// `SqliteWorkoutRepo` keeps them in SQLite; a use case takes it as `&dyn WorkoutRepo`.
#[async_trait]
pub trait WorkoutRepo: Send + Sync {
    /// The user's workouts, newest first: at most `limit` of them, after skipping
    /// `offset`.
    async fn list(
        &self,
        user: &UserId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Workout>, RepoError>;

    /// The user's workout with this id; `None` when there is none, or it is another
    /// person's.
    async fn get(&self, user: &UserId, id: WorkoutId) -> Result<Option<Workout>, RepoError>;

    /// Keeps a new workout of the user's.
    async fn insert(&self, user: &UserId, workout: &Workout) -> Result<(), RepoError>;

    /// Writes the workout's fields over the stored row; `false` when the user has no
    /// row with its id (nothing is written).
    async fn update(&self, user: &UserId, workout: &Workout) -> Result<bool, RepoError>;

    /// Removes the user's workout with this id; `false` when there was none.
    async fn delete(&self, user: &UserId, id: WorkoutId) -> Result<bool, RepoError>;
}
