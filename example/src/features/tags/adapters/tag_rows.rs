//! The rows of one tag: a struct per table, a field per column as the migration made
//! them, and the three functions that turn a `Tag` into rows and back. `to_rows`, `from_rows`
//! and `full_sample` are written by hand or by a model; the guide beside the generator,
//! .sorcerer/spellbook/generators/persistence/guidance/mapping.md, says how.

use crate::features::tags::domain::tag::*;
use crate::shared::repo::RepoError;

// The key of a row whose part has no id of its own: `to_rows` makes a fresh one for each such row
// on every save (`RowId::new()`), and the rows under it carry it as their parent. Stored as text,
// like every id.
crate::id_newtype!(RowId);

/// A row of `tags`: one Tag.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct TagRow {
    pub tag_key: TagId,
    pub name: String,
}

/// Every row of one tag, a field per table, parents first: the root's row, then each
/// part's rows in the order `to_rows` walks them.
#[derive(Debug, Clone, PartialEq)]
pub struct TagRows {
    pub tags: TagRow,
}

/// The rows of one tag: its root's row, then every part's row, parents first and each
/// list in its order. A part's row carries its parent's key and, in a list, its place from 0
/// (`position_of`).
pub fn to_rows(tag: &Tag) -> TagRows {
    TagRows {
        tags: TagRow {
            tag_key: tag.id,
            name: tag.name.clone(),
        },
    }
}

/// The tag the rows hold, built back with a struct literal. A stored value that does not
/// read as its field's type, a part whose parent row is missing, or a list whose positions are not
/// 0, 1, 2, … is `RepoError::Corrupt`, naming the table and the row.
pub fn from_rows(rows: TagRows) -> Result<Tag, RepoError> {
    let row = rows.tags;
    Ok(Tag {
        id: row.tag_key,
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

/// One tag that uses every part of the model, for the tests: two items or more in each
/// list, parts at every level, each optional value set in one place and empty in another.
/// Tag is shared, so it has no owner; each reference is an id the caller has stored.
#[cfg(test)]
pub fn full_sample() -> Tag {
    Tag {
        id: TagId::new(),
        name: crate::shared::test::sample_text(),
    }
}

/// The same tag with the last item of each of the root's lists taken off, and every
/// part under that item: a smaller one to save over the first, for the tests that a save replaces
/// the parts.
///
/// Example: a list of items `a`, `b` and `c` comes back as `a` and `b`, and the parts of `c` are
/// gone with it.
#[cfg(test)]
pub fn with_last_items_removed(tag: &Tag) -> Result<Tag, RepoError> {
    let rows = to_rows(tag);
    from_rows(TagRows { tags: rows.tags })
}

/// The same tag under a fresh id: its parts' rows move with it, and a part with an id
/// of its own keeps that id. For the tests that one part cannot be in two tags.
#[cfg(test)]
pub fn copy_with_a_new_id(tag: &Tag) -> Result<Tag, RepoError> {
    let mut rows = to_rows(tag);
    let id = TagId::new();
    rows.tags.tag_key = id;
    from_rows(rows)
}

#[cfg(test)]
#[path = "tag_rows_test.rs"]
mod tests;
