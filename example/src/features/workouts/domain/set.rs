//! Set: one of a person's sets.

use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::shared::form::FieldErrors;

crate::id_newtype!(SetId);

/// The fields no two of a person's sets may share, as the form names them: the
/// database keeps each with a unique index on `(user_id, field)`, and a second row with the same
/// value gets "Already taken" on that field. Empty when no field is unique.
///
/// Example: with `name:text:unique` it is `&["name"]`, and two of one person's rows cannot have
/// the same name, while two people may each have one.
pub const UNIQUE: &[&str] = &[
    // unique fields
];

/// One of a person's sets.
#[derive(Debug, Clone, PartialEq)]
pub struct Set {
    pub id: SetId,
    pub user_id: UserId,
    pub workout_id: WorkoutId,
    pub exercise_id: ExerciseId,
    pub reps: i64,
    pub weight_kg: f64,
    pub rpe: Option<f64>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// What a person gives to make a new set or to change one: every field but the id, the
/// owner and the times.
#[derive(Debug, Clone, PartialEq)]
pub struct SetInput {
    pub workout_id: WorkoutId,
    pub exercise_id: ExerciseId,
    pub reps: i64,
    pub weight_kg: f64,
    pub rpe: Option<f64>,
}

impl Set {
    /// A new set of `user`'s, made at `now`, when `input` keeps the rules: every
    /// required text filled in, and what `invariants` adds. Otherwise every message, field by
    /// field.
    ///
    /// Example: with a required text left as spaces, the error has `Fill this in` for it.
    pub fn new(user: UserId, input: SetInput, now: OffsetDateTime) -> Result<Set, FieldErrors> {
        let input = checked(input)?;
        Ok(Set::from_parts(SetId::new(), user, input, now, now))
    }

    /// This set with `input`'s values, changed at `now`, under the same rules as
    /// `new`. The id, the owner and the time it was made stay.
    pub fn update(self, input: SetInput, now: OffsetDateTime) -> Result<Set, FieldErrors> {
        let input = checked(input)?;
        Ok(Set::from_parts(
            self.id,
            self.user_id,
            input,
            self.created_at,
            now,
        ))
    }

    /// The input that makes this set again: what its edit form starts from.
    pub fn as_input(&self) -> SetInput {
        SetInput {
            workout_id: self.workout_id,
            exercise_id: self.exercise_id,
            reps: self.reps,
            weight_kg: self.weight_kg,
            rpe: self.rpe,
            // input fields
        }
    }

    /// How a list or a `<select>` names this set: its first field, as text (empty
    /// when that field is). Change it to what reads best.
    pub fn label(&self) -> String {
        self.workout_id.to_string()
    }

    /// The one place a new set is put together from its parts.
    fn from_parts(
        id: SetId,
        user_id: UserId,
        input: SetInput,
        created_at: OffsetDateTime,
        updated_at: OffsetDateTime,
    ) -> Set {
        Set {
            id,
            user_id,
            workout_id: input.workout_id,
            exercise_id: input.exercise_id,
            reps: input.reps,
            weight_kg: input.weight_kg,
            rpe: input.rpe,
            // fields
            created_at,
            updated_at,
        }
    }
}

/// `input` when it keeps the rules: each required text filled in, and `invariants`. Otherwise
/// every message.
fn checked(input: SetInput) -> Result<SetInput, FieldErrors> {
    let errors = invariants(&input);
    // checks
    errors.or_ok(input)
}

/// The rules every set keeps beyond "filled in", as messages per field; none when it
/// keeps them. A rule that needs other rows is not one of these: a value unique to the person is
/// a field written `name:text:unique` (or `spellbook new add-unique` for a model already made),
/// kept by the database and listed in `UNIQUE`.
fn invariants(input: &SetInput) -> FieldErrors {
    FieldErrors::default()
        .with_when(input.reps < 1, "reps", "At least 1")
        .with_when(input.weight_kg < 0.0, "weight_kg", "Not below 0")
}

/// An input every rule of the fields accepts: the one sample the tests of the domain, the
/// repository and the form all start from. When a rule refuses one of these values, change it
/// here and every test follows.
///
/// Example: with a rule that `rpe` is at most 10, change its `82.5` to `7.5`.
#[cfg(test)]
pub fn sample_input() -> SetInput {
    SetInput {
        workout_id: WorkoutId::new(),
        exercise_id: ExerciseId::new(),
        reps: 5,
        weight_kg: 82.5,
        rpe: Some(82.5),
        // sample input fields
    }
}

#[cfg(test)]
#[path = "set_test.rs"]
mod tests;
