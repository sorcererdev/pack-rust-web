//! One of a person's workouts, by its id: what editing it starts from.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

/// `user`'s workout `id`; `None` when there is none, or it is another person's.
pub async fn find_workout(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
    id: WorkoutId,
) -> Result<Option<Workout>, RepoError> {
    workout_repo.get(user, id).await
}

#[cfg(test)]
#[path = "find_workout_test.rs"]
mod tests;
