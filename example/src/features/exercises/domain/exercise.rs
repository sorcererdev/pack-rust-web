//! Exercise: one of a person's exercises.

use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::shared::form::FieldErrors;

crate::id_newtype!(ExerciseId);

/// The fields no two of a person's exercises may share, as the form names them: the
/// database keeps each with a unique index on `(user_id, field)`, and a second row with the same
/// value gets "Already taken" on that field. Empty when no field is unique.
///
/// Example: with `name:text:unique` it is `&["name"]`, and two of one person's rows cannot have
/// the same name, while two people may each have one.
pub const UNIQUE: &[&str] = &[
    "name",
    // unique fields
];

/// The longest name accepted.
pub const LONGEST_NAME: usize = 80;

/// One of a person's exercises.
#[derive(Debug, Clone, PartialEq)]
pub struct Exercise {
    pub id: ExerciseId,
    pub user_id: UserId,
    pub name: String,
    pub muscle_group: Option<String>,
    pub notes: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// What a person gives to make a new exercise or to change one: every field but the id, the
/// owner and the times.
#[derive(Debug, Clone, PartialEq)]
pub struct ExerciseInput {
    pub name: String,
    pub muscle_group: Option<String>,
    pub notes: Option<String>,
}

impl Exercise {
    /// A new exercise of `user`'s, made at `now`, when `input` keeps the rules: every
    /// required text filled in, and what `invariants` adds. Otherwise every message, field by
    /// field.
    ///
    /// Example: with a required text left as spaces, the error has `Fill this in` for it.
    pub fn new(
        user: UserId,
        input: ExerciseInput,
        now: OffsetDateTime,
    ) -> Result<Exercise, FieldErrors> {
        let input = checked(input)?;
        Ok(Exercise::from_parts(
            ExerciseId::new(),
            user,
            input,
            now,
            now,
        ))
    }

    /// This exercise with `input`'s values, changed at `now`, under the same rules as
    /// `new`. The id, the owner and the time it was made stay.
    pub fn update(
        self,
        input: ExerciseInput,
        now: OffsetDateTime,
    ) -> Result<Exercise, FieldErrors> {
        let input = checked(input)?;
        Ok(Exercise::from_parts(
            self.id,
            self.user_id,
            input,
            self.created_at,
            now,
        ))
    }

    /// The input that makes this exercise again: what its edit form starts from.
    pub fn as_input(&self) -> ExerciseInput {
        ExerciseInput {
            name: self.name.clone(),
            muscle_group: self.muscle_group.clone(),
            notes: self.notes.clone(),
            // input fields
        }
    }

    /// How a list or a `<select>` names this exercise: its first field, as text (empty
    /// when that field is). Change it to what reads best.
    pub fn label(&self) -> String {
        self.name.clone()
    }

    /// The one place a new exercise is put together from its parts.
    fn from_parts(
        id: ExerciseId,
        user_id: UserId,
        input: ExerciseInput,
        created_at: OffsetDateTime,
        updated_at: OffsetDateTime,
    ) -> Exercise {
        Exercise {
            id,
            user_id,
            name: input.name,
            muscle_group: input.muscle_group,
            notes: input.notes,
            // fields
            created_at,
            updated_at,
        }
    }
}

/// `input` when it keeps the rules: each required text filled in, and `invariants`. Otherwise
/// every message.
fn checked(input: ExerciseInput) -> Result<ExerciseInput, FieldErrors> {
    let errors = invariants(&input);
    let errors = errors.with_when(input.name.trim().is_empty(), "name", "Fill this in");
    // checks
    errors.or_ok(input)
}

/// The rules every exercise keeps beyond "filled in", as messages per field; none when it
/// keeps them. A rule that needs other rows is not one of these: a value unique to the person is
/// a field written `name:text:unique` (or `spellbook new add-unique` for a model already made),
/// kept by the database and listed in `UNIQUE`.
fn invariants(input: &ExerciseInput) -> FieldErrors {
    FieldErrors::default().with_when(
        input.name.trim().chars().count() > LONGEST_NAME,
        "name",
        format!("Use at most {LONGEST_NAME} characters"),
    )
}

/// An input every rule of the fields accepts: the one sample the tests of the domain, the
/// repository and the form all start from. When a rule refuses one of these values, change it
/// here and every test follows.
///
/// Example: with a rule that `rpe` is at most 10, change its `82.5` to `7.5`.
#[cfg(test)]
pub fn sample_input() -> ExerciseInput {
    ExerciseInput {
        name: crate::shared::test::sample_text(),
        muscle_group: Some(crate::shared::test::sample_text()),
        notes: Some(crate::shared::test::sample_text()),
        // sample input fields
    }
}

#[cfg(test)]
#[path = "exercise_test.rs"]
mod tests;
