// spellbook:owned by persistence. Edits are lost: spellbook sync writes this file again (template .sorcerer/spellbook/generators/persistence/templates/rows.rs.dt, inputs in .sorcerer/spellbook/owned.toml).
//! The rows of one note: a struct per table, a field per column as the migration made
//! them, and the functions that turn a `Note` into rows and back. Every function here is
//! written from the model and the approved tables: one per table and one per value kept inside a
//! row, each calling the functions of what it holds.
//!
//! If this does not build after the root changed, it is because this file follows the tables
//! approved for the model as it was (`spellbook status` says so too). Running the storage step
//! again (Persistence, for Note) does not mend it yet: it stops on `ports/note_repo.rs`,
//! which is already there. Until it does, add the column by hand here, to the migration and to
//! the SQL of `sqlite_note_repo.rs` (the pack's README, "Known limits of the rows file").
//!
//! The functions here carry `#[rustfmt::skip]`: spellbook writes this file whole, and its lines
//! depend on the names in the model, so `cargo fmt` leaves them as written and the two never
//! trade edits.

use crate::features::accounts::domain::user::UserId;

use crate::features::notes::domain::note::*;
use crate::shared::repo::RepoError;

use crate::features::todos::domain::todo_list::TodoListId;

// The key of a row whose part has no id of its own: `to_rows` makes a fresh one for each such row
// on every save (`RowId::new()`), and the rows under it carry it as their parent. Stored as text,
// like every id.
crate::id_newtype!(RowId);

/// A row of `notes`: one Note.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct NoteRow {
    pub id: NoteId,
    pub owner_id: UserId,
    pub text: String,
    pub list_id: TodoListId,
}

/// Every row of one note, a field per table, parents first: the root's row, then each
/// part's rows in the order `to_rows` walks them.
#[derive(Debug, Clone, PartialEq)]
pub struct NoteRows {
    pub notes: NoteRow,
}

/// The rows of one note: its root's row, then every part's row, parents first and each
/// list in its order. A part's row carries its parent's key and, in a list, its place from 0
/// (`position_of`).
#[rustfmt::skip]
pub fn to_rows(note: &Note) -> NoteRows {
    let key = note.id;
    NoteRows {
        notes: notes_row(note, key),
    }
}

/// The row of `notes` that holds one Note: each column from its field, and
/// a value kept inside the row from its parts.
#[rustfmt::skip]
fn notes_row(
    value: &Note,
    key: NoteId,
) -> NoteRow {
    NoteRow {
        id: key,
        owner_id: value.owner.to_owned(),
        text: value.text.to_owned(),
        list_id: value.list.to_owned(),
    }
}

/// The note the rows hold, built back with struct literals. A part whose parent row is
/// missing, a list whose positions are not 0, 1, 2, …, a value kept in a table of its own with no
/// row or two, or a stored value that does not read as its field's type is `RepoError::Corrupt`,
/// naming the table and the row.
///
/// If this does not build after the root changed, a field added to `Note` waits for its
/// column: a struct literal names every field (the head of this file says what to do).
#[rustfmt::skip]
pub fn from_rows(rows: NoteRows) -> Result<Note, RepoError> {
    notes_value(&rows.notes)
}

/// The Note one row of `notes` holds.
#[rustfmt::skip]
fn notes_value(
    row: &NoteRow,
) -> Result<Note, RepoError> {
    Ok(Note {
        id: row.id.to_owned(),
        owner: row.owner_id.to_owned(),
        text: row.text.to_owned(),
        list: row.list_id.to_owned(),
    })
}

/// A list index as the position column keeps it, for `to_rows` and for the order `from_rows`
/// checks. No list holds more than `i64::MAX` items, so the fallback is never taken.
///
/// Example: the third item of a list, index 2, has position `2`.
pub fn position_of(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}

/// One note that uses every part of the model, for the tests: three items in each
/// list and parts at every level. Down a list, the first item sets every optional value; the
/// second keeps its optional parts but leaves their optional fields empty; the third leaves its
/// optional parts empty. An enum takes its variants in turn down a list.
/// It belongs to `owner`; each reference is an id the caller has stored.
#[cfg(test)]
#[rustfmt::skip]
pub fn full_sample(
    owner: UserId,
    note_list: TodoListId,
) -> Note {
    Sample {
        owner,
        note_list,
    }
    .notes()
}

/// What `full_sample` builds from: the ids it was given.
#[cfg(test)]
#[derive(Clone, Copy)]
#[rustfmt::skip]
struct Sample {
    owner: UserId,
    note_list: TodoListId,
}

#[cfg(test)]
#[rustfmt::skip]
impl Sample {

    /// A sample Note for `notes`.
    fn notes(self) -> Note {
        Note {
            id: NoteId::new(),
            owner: self.owner,
            text: crate::shared::test::sample_text(),
            list: self.note_list,
        }
    }
}

/// The same note with the last item of each of the root's lists taken off, and every
/// part under that item: a smaller one to save over the first, for the tests that a save replaces
/// the parts.
///
/// Example: a list of items `a`, `b` and `c` comes back as `a` and `b`, and the parts of `c` are
/// gone with it.
#[cfg(test)]
#[rustfmt::skip]
pub fn with_last_items_removed(note: &Note) -> Result<Note, RepoError> {
    let rows = to_rows(note);
    from_rows(NoteRows {
        notes: rows.notes,
    })
}

/// The same note under a fresh id: its parts' rows move with it, and a part with an id
/// of its own keeps that id. For the tests that one part cannot be in two notes.
#[cfg(test)]
#[rustfmt::skip]
pub fn copy_with_a_new_id(note: &Note) -> Result<Note, RepoError> {
    let mut rows = to_rows(note);
    let id = NoteId::new();
    rows.notes.id = id;
    from_rows(rows)
}

#[cfg(test)]
#[path = "note_rows_test.rs"]
mod tests;
