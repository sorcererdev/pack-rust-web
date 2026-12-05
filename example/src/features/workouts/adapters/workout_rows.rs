// spellbook:owned by persistence. Edits are lost: spellbook sync writes this file again (template .sorcerer/spellbook/generators/persistence/templates/rows.rs.dt, inputs in .sorcerer/spellbook/owned.toml).
//! The rows of one workout: a struct per table, a field per column as the migration made
//! them, and the functions that turn a `Workout` into rows and back. Every function here is
//! written from the model and the approved tables: one per table and one per value kept inside a
//! row, each calling the functions of what it holds.
//!
//! If this does not build after the root changed, it is because this file follows the tables
//! approved for the model as it was (`spellbook status` says so too). Running the storage step
//! again (Persistence, for Workout) does not mend it yet: it stops on `ports/workout_repo.rs`,
//! which is already there. Until it does, add the column by hand here, to the migration and to
//! the SQL of `sqlite_workout_repo.rs` (the pack's README, "Known limits of the rows file").
//!
//! The functions here carry `#[rustfmt::skip]`: spellbook writes this file whole, and its lines
//! depend on the names in the model, so `cargo fmt` leaves them as written and the two never
//! trade edits.

use crate::features::accounts::domain::user::UserId;

use time::Date;

use crate::features::workouts::domain::workout::*;
use crate::shared::repo::RepoError;

use crate::features::exercises::domain::exercise::ExerciseId;

// The key of a row whose part has no id of its own: `to_rows` makes a fresh one for each such row
// on every save (`RowId::new()`), and the rows under it carry it as their parent. Stored as text,
// like every id.
crate::id_newtype!(RowId);

/// A row of `workouts`: one Workout.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct WorkoutRow {
    pub id: WorkoutId,
    pub owner_id: UserId,
    pub performed_on: Date,
}

/// A row of `entries`: one Entry, under its row of `workouts`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct EntryRow {
    pub id: EntryId,
    pub workout_id: WorkoutId,
    pub position: i64,
    pub exercise_id: ExerciseId,
}

/// A row of `sets`: one Set, under its row of `entries`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct SetRow {
    pub id: SetId,
    pub entry_id: EntryId,
    pub position: i64,
    pub reps: i64,
    pub weight: f64,
}

/// Every row of one workout, a field per table, parents first: the root's row, then each
/// part's rows in the order `to_rows` walks them.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkoutRows {
    pub workouts: WorkoutRow,
    pub entries: Vec<EntryRow>,
    pub sets: Vec<SetRow>,
}

/// The rows of one workout: its root's row, then every part's row, parents first and each
/// list in its order. A part's row carries its parent's key and, in a list, its place from 0
/// (`position_of`).
#[rustfmt::skip]
pub fn to_rows(workout: &Workout) -> WorkoutRows {
    let key = workout.id;
    let mut rows = WorkoutRows {
        workouts: workouts_row(workout, key),
        entries: Vec::new(),
        sets: Vec::new(),
    };
    add_workouts_parts(&mut rows, workout, key);
    rows
}

/// Adds the rows of everything one Workout holds, under its key: each list item at its
/// place.
#[rustfmt::skip]
fn add_workouts_parts(
    rows: &mut WorkoutRows,
    value: &Workout,
    key: WorkoutId,
) {
    for (index, item) in value.entries.iter().enumerate() {
        add_entries(rows, item, key, position_of(index));
    }
}

/// The row of `workouts` that holds one Workout: each column from its field, and
/// a value kept inside the row from its parts.
#[rustfmt::skip]
fn workouts_row(
    value: &Workout,
    key: WorkoutId,
) -> WorkoutRow {
    WorkoutRow {
        id: key,
        owner_id: value.owner.to_owned(),
        performed_on: value.performed_on.to_owned(),
    }
}

/// Adds the row of one Entry to `entries`, under its parent's key,
/// at its place in the list. Then the rows of what it holds.
#[rustfmt::skip]
fn add_entries(
    rows: &mut WorkoutRows,
    value: &Entry,
    parent: WorkoutId,
    position: i64,
) {
    let key = value.id;
    rows.entries.push(entries_row(value, key, parent, position));
    add_entries_parts(rows, value, key);
}

/// Adds the rows of everything one Entry holds, under its key: each list item at its
/// place.
#[rustfmt::skip]
fn add_entries_parts(
    rows: &mut WorkoutRows,
    value: &Entry,
    key: EntryId,
) {
    for (index, item) in value.sets.iter().enumerate() {
        add_sets(rows, item, key, position_of(index));
    }
}

/// The row of `entries` that holds one Entry: each column from its field, and
/// a value kept inside the row from its parts.
#[rustfmt::skip]
fn entries_row(
    value: &Entry,
    key: EntryId,
    parent: WorkoutId,
    position: i64,
) -> EntryRow {
    EntryRow {
        id: key,
        workout_id: parent,
        position,
        exercise_id: value.exercise.to_owned(),
    }
}

/// Adds the row of one Set to `sets`, under its parent's key,
/// at its place in the list.
#[rustfmt::skip]
fn add_sets(
    rows: &mut WorkoutRows,
    value: &Set,
    parent: EntryId,
    position: i64,
) {
    let key = value.id;
    rows.sets.push(sets_row(value, key, parent, position));
}

/// The row of `sets` that holds one Set: each column from its field, and
/// a value kept inside the row from its parts.
#[rustfmt::skip]
fn sets_row(
    value: &Set,
    key: SetId,
    parent: EntryId,
    position: i64,
) -> SetRow {
    SetRow {
        id: key,
        entry_id: parent,
        position,
        reps: value.reps.to_owned(),
        weight: value.weight.to_owned(),
    }
}

/// The workout the rows hold, built back with struct literals. A part whose parent row is
/// missing, a list whose positions are not 0, 1, 2, …, a value kept in a table of its own with no
/// row or two, or a stored value that does not read as its field's type is `RepoError::Corrupt`,
/// naming the table and the row.
///
/// If this does not build after the root changed, a field added to `Workout` waits for its
/// column: a struct literal names every field (the head of this file says what to do).
#[rustfmt::skip]
pub fn from_rows(rows: WorkoutRows) -> Result<Workout, RepoError> {
    parents_are_there(&rows)?;
    workouts_value(&rows.workouts, &rows)
}

/// Every part's row points at a row of its parent's table. The first that does not is
/// `RepoError::Corrupt`, naming the row, its parent column and the parent's table.
///
/// Example: `sets 0192f0c1-…: entry_id 0192f0c2-… is no row of entries`.
#[rustfmt::skip]
fn parents_are_there(rows: &WorkoutRows) -> Result<(), RepoError> {
    for row in &rows.entries {
        if row.workout_id != rows.workouts.id {
            return Err(RepoError::Corrupt(format!(
                "entries {}: workout_id {} is no row of workouts",
                row.id, row.workout_id
            )));
        }
    }
    for row in &rows.sets {
        if !rows
            .entries
            .iter()
            .any(|parent| parent.id == row.entry_id)
        {
            return Err(RepoError::Corrupt(format!(
                "sets {}: entry_id {} is no row of entries",
                row.id, row.entry_id
            )));
        }
    }
    Ok(())
}

/// One parent's rows sorted by position, when the positions are 0, 1, 2, … A gap or a repeat is
/// `RepoError::Corrupt`, naming the table and the parent.
///
/// Example: `sets of 0192…: position 1 is missing or repeated`.
#[rustfmt::skip]
fn in_order<'a, R>(
    table: &str,
    parent: impl std::fmt::Display,
    mut rows: Vec<&'a R>,
    position: impl Fn(&R) -> i64,
) -> Result<Vec<&'a R>, RepoError> {
    rows.sort_by_key(|row| position(row));
    let first_wrong = (0..rows.len()).find(|index| position(rows[*index]) != position_of(*index));
    match first_wrong {
        Some(index) => Err(RepoError::Corrupt(format!(
            "{table} of {parent}: position {index} is missing or repeated"
        ))),
        None => Ok(rows),
    }
}

/// The Workout one row of `workouts` holds. What it holds comes
/// from the rows of its parts.
#[rustfmt::skip]
fn workouts_value(
    row: &WorkoutRow,
    rows: &WorkoutRows,
) -> Result<Workout, RepoError> {
    Ok(Workout {
        id: row.id.to_owned(),
        owner: row.owner_id.to_owned(),
        performed_on: row.performed_on.to_owned(),
        entries: entries_of(row.id, rows)?,
    })
}

/// The entries of one Workout, from its rows in `entries`,
/// in their order.
#[rustfmt::skip]
fn entries_of(
    parent: WorkoutId,
    rows: &WorkoutRows,
) -> Result<Vec<Entry>, RepoError> {
    let own = rows
        .entries
        .iter()
        .filter(|row| row.workout_id == parent)
        .collect();
    in_order("entries", parent, own, |row| row.position)?
        .into_iter()
        .map(|row| entries_value(row, rows))
        .collect()
}

/// The Entry one row of `entries` holds. What it holds comes
/// from the rows of its parts.
#[rustfmt::skip]
fn entries_value(
    row: &EntryRow,
    rows: &WorkoutRows,
) -> Result<Entry, RepoError> {
    Ok(Entry {
        id: row.id.to_owned(),
        exercise: row.exercise_id.to_owned(),
        sets: sets_of(row.id, rows)?,
    })
}

/// The sets of one Entry, from its rows in `sets`,
/// in their order.
#[rustfmt::skip]
fn sets_of(
    parent: EntryId,
    rows: &WorkoutRows,
) -> Result<Vec<Set>, RepoError> {
    let own = rows
        .sets
        .iter()
        .filter(|row| row.entry_id == parent)
        .collect();
    in_order("sets", parent, own, |row| row.position)?
        .into_iter()
        .map(sets_value)
        .collect()
}

/// The Set one row of `sets` holds.
#[rustfmt::skip]
fn sets_value(
    row: &SetRow,
) -> Result<Set, RepoError> {
    Ok(Set {
        id: row.id.to_owned(),
        reps: row.reps.to_owned(),
        weight: row.weight.to_owned(),
    })
}

/// A list index as the position column keeps it, for `to_rows` and for the order `from_rows`
/// checks. No list holds more than `i64::MAX` items, so the fallback is never taken.
///
/// Example: the third item of a list, index 2, has position `2`.
pub fn position_of(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}

/// One workout that uses every part of the model, for the tests: three items in each
/// list and parts at every level. Down a list, the first item sets every optional value; the
/// second keeps its optional parts but leaves their optional fields empty; the third leaves its
/// optional parts empty. An enum takes its variants in turn down a list.
/// It belongs to `owner`; each reference is an id the caller has stored.
#[cfg(test)]
#[rustfmt::skip]
pub fn full_sample(
    owner: UserId,
    entry_exercise: ExerciseId,
) -> Workout {
    Sample {
        owner,
        entry_exercise,
        place: 0,
    }
    .workouts()
}

/// What `full_sample` builds from: the ids it was given, and the place of the
/// item being built in its list (0 for the first).
#[cfg(test)]
#[derive(Clone, Copy)]
#[rustfmt::skip]
struct Sample {
    owner: UserId,
    entry_exercise: ExerciseId,
    place: usize,
}

#[cfg(test)]
#[rustfmt::skip]
impl Sample {
    /// The sample of the next item of a list: the second leaves optional fields empty, the third
    /// optional parts too, and each item takes the next variant of an enum.
    fn later(self) -> Sample {
        Sample {
            place: self.place + 1,
            ..self
        }
    }

    /// A sample Workout for `workouts`.
    fn workouts(self) -> Workout {
        Workout {
            id: WorkoutId::new(),
            owner: self.owner,
            performed_on: time::macros::date!(2026 - 11 - 27),
            entries: vec![self.entries(), self.later().entries(), self.later().later().entries()],
        }
    }

    /// A sample Entry for `entries`.
    fn entries(self) -> Entry {
        Entry {
            id: EntryId::new(),
            exercise: self.entry_exercise,
            sets: vec![self.sets(), self.later().sets(), self.later().later().sets()],
        }
    }

    /// A sample Set for `sets`.
    fn sets(self) -> Set {
        Set {
            id: SetId::new(),
            reps: 5,
            weight: 82.5,
        }
    }
}

/// The same workout with the last item of each of the root's lists taken off, and every
/// part under that item: a smaller one to save over the first, for the tests that a save replaces
/// the parts.
///
/// Example: a list of items `a`, `b` and `c` comes back as `a` and `b`, and the parts of `c` are
/// gone with it.
#[cfg(test)]
#[rustfmt::skip]
pub fn with_last_items_removed(workout: &Workout) -> Result<Workout, RepoError> {
    let rows = to_rows(workout);
    let entries = rows.entries[..rows.entries.len().saturating_sub(1)].to_vec();
    let sets = rows
        .sets
        .into_iter()
        .filter(|row| entries.iter().any(|parent| parent.id == row.entry_id))
        .collect::<Vec<_>>();
    from_rows(WorkoutRows {
        workouts: rows.workouts,
        entries,
        sets,
    })
}

/// The same workout under a fresh id: its parts' rows move with it, and a part with an id
/// of its own keeps that id. For the tests that one part cannot be in two workouts.
#[cfg(test)]
#[rustfmt::skip]
pub fn copy_with_a_new_id(workout: &Workout) -> Result<Workout, RepoError> {
    let mut rows = to_rows(workout);
    let id = WorkoutId::new();
    rows.workouts.id = id;
    for row in &mut rows.entries {
        row.workout_id = id;
    }
    from_rows(rows)
}

#[cfg(test)]
#[path = "workout_rows_test.rs"]
mod tests;
