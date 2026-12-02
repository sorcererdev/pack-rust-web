//! The rows of one note: a struct per table, a field per column as the migration made
//! them, and the three functions that turn a `Note` into rows and back. `to_rows`, `from_rows`
//! and `full_sample` are written by hand or by a model; the guide beside the generator,
//! .sorcerer/spellbook/generators/persistence/guidance/mapping.md, says how.

use crate::features::accounts::domain::user::UserId;
use crate::features::notes::domain::note::*;
use crate::shared::repo::RepoError;

// The key of a row whose part has no id of its own: `to_rows` makes a fresh one for each such row
// on every save (`RowId::new()`), and the rows under it carry it as their parent. Stored as text,
// like every id.
crate::id_newtype!(RowId);

// The path of each id type a reference column keeps, from the root it refers to and the type's
// name: `id_type!(Tag: TagId)` is `crate::features::tags::domain::tag::TagId`.
macro_rules! id_type {
    (TodoList: TodoListId) => {
        crate::features::todos::domain::todo_list::TodoListId
    };
}

/// A row of `notes`: one Note.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct NoteRow {
    pub id: NoteId,
    pub owner_id: UserId,
    pub text: String,
    pub list_id: id_type!(TodoList: TodoListId),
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
pub fn to_rows(note: &Note) -> NoteRows {
    NoteRows {
        notes: NoteRow {
            id: note.id,
            owner_id: note.owner,
            text: note.text.clone(),
            list_id: note.list,
        },
    }
}

/// The note the rows hold, built back with a struct literal. A stored value that does not
/// read as its field's type, a part whose parent row is missing, or a list whose positions are not
/// 0, 1, 2, … is `RepoError::Corrupt`, naming the table and the row.
pub fn from_rows(rows: NoteRows) -> Result<Note, RepoError> {
    let row = rows.notes;
    Ok(Note {
        id: row.id,
        owner: row.owner_id,
        text: row.text,
        list: row.list_id,
    })
}

/// A list index as the position column keeps it, for `to_rows` and for the order `from_rows`
/// checks. No list holds more than `i64::MAX` items, so the fallback is never taken.
///
/// Example: the third item of a list, index 2, has position `2`.
pub fn position_of(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}

/// One note that uses every part of the model, for the tests: two items or more in each
/// list, parts at every level, each optional value set in one place and empty in another.
/// It belongs to `owner`; each reference is an id the caller has stored.
#[cfg(test)]
pub fn full_sample(
    owner: crate::features::accounts::domain::user::UserId,
    note_list: crate::features::todos::domain::todo_list::TodoListId,
) -> Note {
    Note {
        id: NoteId::new(),
        owner,
        text: "Bring the ladder".to_owned(),
        list: note_list,
    }
}

/// The same note with the last item of each of the root's lists taken off, and every
/// part under that item: a smaller one to save over the first, for the tests that a save replaces
/// the parts.
///
/// Example: a list of items `a`, `b` and `c` comes back as `a` and `b`, and the parts of `c` are
/// gone with it.
#[cfg(test)]
pub fn with_last_items_removed(note: &Note) -> Result<Note, RepoError> {
    let rows = to_rows(note);
    from_rows(NoteRows { notes: rows.notes })
}

/// The same note under a fresh id: its parts' rows move with it, and a part with an id
/// of its own keeps that id. For the tests that one part cannot be in two notes.
#[cfg(test)]
pub fn copy_with_a_new_id(note: &Note) -> Result<Note, RepoError> {
    let mut rows = to_rows(note);
    let id = NoteId::new();
    rows.notes.id = id;
    from_rows(rows)
}

#[cfg(test)]
#[path = "note_rows_test.rs"]
mod tests;
