//! Workout: one of a person's workouts.

use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::shared::form::FieldErrors;

crate::id_newtype!(WorkoutId);

/// The fields no two of a person's workouts may share, as the form names them: the
/// database keeps each with a unique index on `(user_id, field)`, and a second row with the same
/// value gets "Already taken" on that field. Empty when no field is unique.
///
/// Example: with `name:text:unique` it is `&["name"]`, and two of one person's rows cannot have
/// the same name, while two people may each have one.
pub const UNIQUE: &[&str] = &[
    // unique fields
];

/// One of a person's workouts.
#[derive(Debug, Clone, PartialEq)]
pub struct Workout {
    pub id: WorkoutId,
    pub user_id: UserId,
    pub performed_on: time::Date,
    pub started_at: Option<time::OffsetDateTime>,
    pub notes: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// What a person gives to make a new workout or to change one: every field but the id, the
/// owner and the times.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkoutInput {
    pub performed_on: time::Date,
    pub started_at: Option<time::OffsetDateTime>,
    pub notes: Option<String>,
}

impl Workout {
    /// A new workout of `user`'s, made at `now`, when `input` keeps the rules: every
    /// required text filled in, and what `invariants` adds. Otherwise every message, field by
    /// field.
    ///
    /// Example: with a required text left as spaces, the error has `Fill this in` for it.
    pub fn new(
        user: UserId,
        input: WorkoutInput,
        now: OffsetDateTime,
    ) -> Result<Workout, FieldErrors> {
        let input = checked(input)?;
        Ok(Workout::from_parts(WorkoutId::new(), user, input, now, now))
    }

    /// This workout with `input`'s values, changed at `now`, under the same rules as
    /// `new`. The id, the owner and the time it was made stay.
    pub fn update(self, input: WorkoutInput, now: OffsetDateTime) -> Result<Workout, FieldErrors> {
        let input = checked(input)?;
        Ok(Workout::from_parts(
            self.id,
            self.user_id,
            input,
            self.created_at,
            now,
        ))
    }

    /// The input that makes this workout again: what its edit form starts from.
    pub fn as_input(&self) -> WorkoutInput {
        WorkoutInput {
            performed_on: self.performed_on,
            started_at: self.started_at,
            notes: self.notes.clone(),
            // input fields
        }
    }

    /// How a list or a `<select>` names this workout: its first field, as text (empty
    /// when that field is). Change it to what reads best.
    pub fn label(&self) -> String {
        self.performed_on.to_string()
    }

    /// The one place a new workout is put together from its parts.
    fn from_parts(
        id: WorkoutId,
        user_id: UserId,
        input: WorkoutInput,
        created_at: OffsetDateTime,
        updated_at: OffsetDateTime,
    ) -> Workout {
        Workout {
            id,
            user_id,
            performed_on: input.performed_on,
            started_at: input.started_at,
            notes: input.notes,
            // fields
            created_at,
            updated_at,
        }
    }
}

/// `input` when it keeps the rules: each required text filled in, and `invariants`. Otherwise
/// every message.
fn checked(input: WorkoutInput) -> Result<WorkoutInput, FieldErrors> {
    let errors = invariants(&input);
    // checks
    errors.or_ok(input)
}

/// The rules every workout keeps beyond "filled in", as messages per field; none when it
/// keeps them. A rule that needs other rows is not one of these: a value unique to the person is
/// a field written `name:text:unique` (or `spellbook new add-unique` for a model already made),
/// kept by the database and listed in `UNIQUE`.
fn invariants(input: &WorkoutInput) -> FieldErrors {
    FieldErrors::default().with_when(
        input
            .started_at
            .is_some_and(|started| started.date() != input.performed_on),
        "started_at",
        "Start on the day of the workout",
    )
}

/// An input every rule of the fields accepts: the one sample the tests of the domain, the
/// repository and the form all start from. When a rule refuses one of these values, change it
/// here and every test follows.
///
/// Example: with a rule that `rpe` is at most 10, change its `82.5` to `7.5`.
#[cfg(test)]
pub fn sample_input() -> WorkoutInput {
    WorkoutInput {
        performed_on: time::macros::date!(2026 - 11 - 27),
        started_at: Some(time::macros::datetime!(2026-11-27 18:30 UTC)),
        notes: Some(crate::shared::test::sample_text()),
        // sample input fields
    }
}

#[cfg(test)]
#[path = "workout_test.rs"]
mod tests;
