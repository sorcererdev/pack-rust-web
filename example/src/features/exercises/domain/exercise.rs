//! An exercise: one movement a person logs sets of (squat, pull-up), in their own catalogue.

use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::shared::form::FieldErrors;

crate::id_newtype!(ExerciseId);

/// The longest name accepted.
pub const LONGEST_NAME: usize = 80;

/// One of a person's exercises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exercise {
    pub id: ExerciseId,
    pub user_id: UserId,
    pub name: String,
    pub created_at: OffsetDateTime,
}

impl Exercise {
    /// A new exercise for `user`, named `name` with the spaces around it removed; an empty or
    /// over-long name is an error on the `name` field.
    ///
    /// Example: `Exercise::new(user, "  Back squat ", now)` is named `Back squat`.
    pub fn new(user: UserId, name: &str, now: OffsetDateTime) -> Result<Exercise, FieldErrors> {
        let name = name.trim();
        if name.is_empty() {
            return Err(FieldErrors::default().with("name", "Give the exercise a name"));
        }
        if name.chars().count() > LONGEST_NAME {
            let message = format!("Use at most {LONGEST_NAME} characters");
            return Err(FieldErrors::default().with("name", message));
        }
        Ok(Exercise {
            id: ExerciseId::new(),
            user_id: user,
            name: name.to_string(),
            created_at: now,
        })
    }
}

#[cfg(test)]
#[path = "exercise_test.rs"]
mod tests;
