// spellbook:owned by persistence. Edits are lost: spellbook sync writes this file again (template .sorcerer/spellbook/generators/persistence/templates/rows.rs.dt, inputs in .sorcerer/spellbook/owned.toml).
//! The rows of one exercise: a struct per table, a field per column as the migration made
//! them, and the functions that turn a `Exercise` into rows and back. Every function here is
//! written from the model and the approved tables: one per table and one per value kept inside a
//! row, each calling the functions of what it holds.
//!
//! If this does not build after the root changed, it is because this file follows the tables
//! approved for the model as it was (`spellbook status` says so too). Running the storage step
//! again (Persistence, for Exercise) does not mend it yet: it stops on `ports/exercise_repo.rs`,
//! which is already there. Until it does, add the column by hand here, to the migration and to
//! the SQL of `sqlite_exercise_repo.rs` (the pack's README, "Known limits of the rows file").
//!
//! The functions here carry `#[rustfmt::skip]`: spellbook writes this file whole, and its lines
//! depend on the names in the model, so `cargo fmt` leaves them as written and the two never
//! trade edits.

use time::Date;

use crate::features::exercises::domain::exercise::*;
use crate::shared::repo::RepoError;

// The key of a row whose part has no id of its own: `to_rows` makes a fresh one for each such row
// on every save (`RowId::new()`), and the rows under it carry it as their parent. Stored as text,
// like every id.
crate::id_newtype!(RowId);

/// A row of `exercises`: one Exercise.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct ExerciseRow {
    pub id: ExerciseId,
    pub name: String,
    pub added_on: Date,
}

/// Every row of one exercise, a field per table, parents first: the root's row, then each
/// part's rows in the order `to_rows` walks them.
#[derive(Debug, Clone, PartialEq)]
pub struct ExerciseRows {
    pub exercises: ExerciseRow,
}

/// The rows of one exercise: its root's row, then every part's row, parents first and each
/// list in its order. A part's row carries its parent's key and, in a list, its place from 0
/// (`position_of`).
#[rustfmt::skip]
pub fn to_rows(exercise: &Exercise) -> ExerciseRows {
    let key = exercise.id;
    ExerciseRows {
        exercises: exercises_row(exercise, key),
    }
}

/// The row of `exercises` that holds one Exercise: each column from its field, and
/// a value kept inside the row from its parts.
#[rustfmt::skip]
fn exercises_row(
    value: &Exercise,
    key: ExerciseId,
) -> ExerciseRow {
    ExerciseRow {
        id: key,
        name: value.name.to_owned(),
        added_on: value.added_on.to_owned(),
    }
}

/// The exercise the rows hold, built back with struct literals. A part whose parent row is
/// missing, a list whose positions are not 0, 1, 2, …, a value kept in a table of its own with no
/// row or two, or a stored value that does not read as its field's type is `RepoError::Corrupt`,
/// naming the table and the row.
///
/// If this does not build after the root changed, a field added to `Exercise` waits for its
/// column: a struct literal names every field (the head of this file says what to do).
#[rustfmt::skip]
pub fn from_rows(rows: ExerciseRows) -> Result<Exercise, RepoError> {
    exercises_value(&rows.exercises)
}

/// The Exercise one row of `exercises` holds.
#[rustfmt::skip]
fn exercises_value(
    row: &ExerciseRow,
) -> Result<Exercise, RepoError> {
    Ok(Exercise {
        id: row.id.to_owned(),
        name: row.name.to_owned(),
        added_on: row.added_on.to_owned(),
    })
}

/// A list index as the position column keeps it, for `to_rows` and for the order `from_rows`
/// checks. No list holds more than `i64::MAX` items, so the fallback is never taken.
///
/// Example: the third item of a list, index 2, has position `2`.
pub fn position_of(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}

/// One exercise that uses every part of the model, for the tests: three items in each
/// list and parts at every level. Down a list, the first item sets every optional value; the
/// second keeps its optional parts but leaves their optional fields empty; the third leaves its
/// optional parts empty. An enum takes its variants in turn down a list.
/// Exercise is shared, so it has no owner; each reference is an id the caller has stored.
#[cfg(test)]
#[rustfmt::skip]
pub fn full_sample(
) -> Exercise {
    Sample {
    }
    .exercises()
}

/// What `full_sample` builds from: the ids it was given.
#[cfg(test)]
#[derive(Clone, Copy)]
#[rustfmt::skip]
struct Sample {
}

#[cfg(test)]
#[rustfmt::skip]
impl Sample {

    /// A sample Exercise for `exercises`.
    fn exercises(self) -> Exercise {
        Exercise {
            id: ExerciseId::new(),
            name: crate::shared::test::sample_text(),
            added_on: time::macros::date!(2026 - 11 - 27),
        }
    }
}

/// The same exercise with the last item of each of the root's lists taken off, and every
/// part under that item: a smaller one to save over the first, for the tests that a save replaces
/// the parts.
///
/// Example: a list of items `a`, `b` and `c` comes back as `a` and `b`, and the parts of `c` are
/// gone with it.
#[cfg(test)]
#[rustfmt::skip]
pub fn with_last_items_removed(exercise: &Exercise) -> Result<Exercise, RepoError> {
    let rows = to_rows(exercise);
    from_rows(ExerciseRows {
        exercises: rows.exercises,
    })
}

/// The same exercise under a fresh id: its parts' rows move with it, and a part with an id
/// of its own keeps that id. For the tests that one part cannot be in two exercises.
#[cfg(test)]
#[rustfmt::skip]
pub fn copy_with_a_new_id(exercise: &Exercise) -> Result<Exercise, RepoError> {
    let mut rows = to_rows(exercise);
    let id = ExerciseId::new();
    rows.exercises.id = id;
    from_rows(rows)
}

#[cfg(test)]
#[path = "exercise_rows_test.rs"]
mod tests;
