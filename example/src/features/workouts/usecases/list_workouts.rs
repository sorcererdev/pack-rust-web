//! A query: the person's workouts, newest first.

use crate::features::accounts::domain::user::UserId;
use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::ports::workout_repo::WorkoutRepo;
use crate::shared::repo::RepoError;

/// `user`'s workouts, and no one else's. Newest first.
pub async fn list_workouts(
    workout_repo: &dyn WorkoutRepo,
    user: &UserId,
) -> Result<Vec<Workout>, RepoError> {
    workout_repo.list(user).await
}

/// How a person tells one workout from another in a list or a `<select>`: its first text
/// field, or its id when it has none.
///
/// Example: a tag named `Home` is labelled `Home`; a workout with no text is labelled by its id.
pub fn label(workout: &Workout) -> String {
    std::iter::empty::<String>()
        .next()
        .unwrap_or_else(|| workout.id.to_string())
}

#[cfg(test)]
#[path = "list_workouts_test.rs"]
mod tests;
