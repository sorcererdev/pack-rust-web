//! The rows of one exercise: a struct per table, a field per column as the migration made
//! them, and the three functions that turn a `Exercise` into rows and back. `to_rows`, `from_rows`
//! and `full_sample` are written by hand or by a model; the guide beside the generator,
//! .sorcerer/spellbook/generators/persistence/guidance/mapping.md, says how.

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
pub fn to_rows(exercise: &Exercise) -> ExerciseRows {
    ExerciseRows {
        exercises: ExerciseRow {
            id: exercise.id,
            name: exercise.name.clone(),
        },
    }
}

/// The exercise the rows hold, built back with a struct literal. A stored value that does not
/// read as its field's type, a part whose parent row is missing, or a list whose positions are not
/// 0, 1, 2, … is `RepoError::Corrupt`, naming the table and the row.
pub fn from_rows(rows: ExerciseRows) -> Result<Exercise, RepoError> {
    let row = rows.exercises;
    Ok(Exercise {
        id: row.id,
        name: row.name,
    })
}

/// A list index as the position column keeps it, for `to_rows` and for the order `from_rows`
/// checks. No list holds more than `i64::MAX` items, so the fallback is never taken.
///
/// Example: the third item of a list, index 2, has position `2`.
pub fn position_of(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}

/// One exercise that uses every part of the model, for the tests: two items or more in each
/// list, parts at every level, each optional value set in one place and empty in another.
/// Exercise is shared, so it has no owner; each reference is an id the caller has stored.
#[cfg(test)]
pub fn full_sample() -> Exercise {
    Exercise {
        id: ExerciseId::new(),
        name: crate::shared::test::sample_text(),
    }
}

/// The same exercise with the last item of each of the root's lists taken off, and every
/// part under that item: a smaller one to save over the first, for the tests that a save replaces
/// the parts.
///
/// Example: a list of items `a`, `b` and `c` comes back as `a` and `b`, and the parts of `c` are
/// gone with it.
#[cfg(test)]
pub fn with_last_items_removed(exercise: &Exercise) -> Result<Exercise, RepoError> {
    let rows = to_rows(exercise);
    from_rows(ExerciseRows {
        exercises: rows.exercises,
    })
}

/// The same exercise under a fresh id: its parts' rows move with it, and a part with an id
/// of its own keeps that id. For the tests that one part cannot be in two exercises.
#[cfg(test)]
pub fn copy_with_a_new_id(exercise: &Exercise) -> Result<Exercise, RepoError> {
    let mut rows = to_rows(exercise);
    let id = ExerciseId::new();
    rows.exercises.id = id;
    from_rows(rows)
}

#[cfg(test)]
#[path = "exercise_rows_test.rs"]
mod tests;
