//! Weigh in: one of a person's bodyweight.

use time::OffsetDateTime;

use crate::features::accounts::domain::user::UserId;
use crate::shared::form::FieldErrors;

crate::id_newtype!(WeighInId);

/// The fields no two of a person's bodyweight may share, as the form names them: the
/// database keeps each with a unique index on `(user_id, field)`, and a second row with the same
/// value gets "Already taken" on that field. Empty when no field is unique.
///
/// Example: with `name:text:unique` it is `&["name"]`, and two of one person's rows cannot have
/// the same name, while two people may each have one.
pub const UNIQUE: &[&str] = &[
    // unique fields
];

/// One of a person's bodyweight.
#[derive(Debug, Clone, PartialEq)]
pub struct WeighIn {
    pub id: WeighInId,
    pub user_id: UserId,
    pub measured_on: time::Date,
    pub kg: f64,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub note: Option<String>,
    pub fasted: bool,
}

/// What a person gives to make a new weigh in or to change one: every field but the id, the
/// owner and the times.
#[derive(Debug, Clone, PartialEq)]
pub struct WeighInInput {
    pub measured_on: time::Date,
    pub kg: f64,
    pub note: Option<String>,
    pub fasted: bool,
}

impl WeighIn {
    /// A new weigh in of `user`'s, made at `now`, when `input` keeps the rules: every
    /// required text filled in, and what `invariants` adds. Otherwise every message, field by
    /// field.
    ///
    /// Example: with a required text left as spaces, the error has `Fill this in` for it.
    pub fn new(
        user: UserId,
        input: WeighInInput,
        now: OffsetDateTime,
    ) -> Result<WeighIn, FieldErrors> {
        let input = checked(input)?;
        Ok(WeighIn::from_parts(WeighInId::new(), user, input, now, now))
    }

    /// This weigh in with `input`'s values, changed at `now`, under the same rules as
    /// `new`. The id, the owner and the time it was made stay.
    pub fn update(self, input: WeighInInput, now: OffsetDateTime) -> Result<WeighIn, FieldErrors> {
        let input = checked(input)?;
        Ok(WeighIn::from_parts(
            self.id,
            self.user_id,
            input,
            self.created_at,
            now,
        ))
    }

    /// The input that makes this weigh in again: what its edit form starts from.
    pub fn as_input(&self) -> WeighInInput {
        WeighInInput {
            measured_on: self.measured_on,
            kg: self.kg,
            note: self.note.clone(),
            fasted: self.fasted,
            // input fields
        }
    }

    /// How a list or a `<select>` names this weigh in: its first field, as text (empty
    /// when that field is). Change it to what reads best.
    pub fn label(&self) -> String {
        self.measured_on.to_string()
    }

    /// The one place a new weigh in is put together from its parts.
    fn from_parts(
        id: WeighInId,
        user_id: UserId,
        input: WeighInInput,
        created_at: OffsetDateTime,
        updated_at: OffsetDateTime,
    ) -> WeighIn {
        WeighIn {
            id,
            user_id,
            measured_on: input.measured_on,
            kg: input.kg,
            note: input.note,
            fasted: input.fasted,
            // fields
            created_at,
            updated_at,
        }
    }
}

/// `input` when it keeps the rules: each required text filled in, and `invariants`. Otherwise
/// every message.
fn checked(input: WeighInInput) -> Result<WeighInInput, FieldErrors> {
    let errors = invariants(&input);

    // checks
    errors.or_ok(input)
}

/// The rules every weigh in keeps beyond "filled in", as messages per field; none when it
/// keeps them. A rule that needs other rows is not one of these: a value unique to the person is
/// a field written `name:text:unique` (or `spellbook new add-unique` for a model already made),
/// kept by the database and listed in `UNIQUE`.
fn invariants(input: &WeighInInput) -> FieldErrors {
    FieldErrors::default().with_when(input.kg <= 0.0, "kg", "More than 0")
}

/// An input every rule of the fields accepts: the one sample the tests of the domain, the
/// repository and the form all start from. When a rule refuses one of these values, change it
/// here and every test follows.
///
/// Example: with a rule that `rpe` is at most 10, change its `82.5` to `7.5`.
#[cfg(test)]
pub fn sample_input() -> WeighInInput {
    WeighInInput {
        measured_on: time::macros::date!(2026 - 11 - 27),
        kg: 82.5,
        note: Some(crate::shared::test::sample_text()),
        fasted: true,
        // sample input fields
    }
}

#[cfg(test)]
#[path = "weigh_in_test.rs"]
mod tests;
