//! A query: every exercise, newest first.

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::ports::exercise_repo::ExerciseRepo;
use crate::shared::repo::RepoError;

/// Every exercise: a shared exercise is everyone's. Newest first.
pub async fn list_exercises(
    exercise_repo: &dyn ExerciseRepo,
    _user: &UserId,
) -> Result<Vec<Exercise>, RepoError> {
    exercise_repo.list().await
}

/// How a person tells one exercise from another in a list or a `<select>`: its first text
/// field, or its id when it has none.
///
/// Example: a tag named `Home` is labelled `Home`; a exercise with no text is labelled by its id.
pub fn label(exercise: &Exercise) -> String {
    std::iter::empty::<String>()
        .chain(std::iter::once(exercise.name().to_string()))
        .next()
        .unwrap_or_else(|| exercise.id().to_string())
}

#[cfg(test)]
#[path = "list_exercises_test.rs"]
mod tests;
