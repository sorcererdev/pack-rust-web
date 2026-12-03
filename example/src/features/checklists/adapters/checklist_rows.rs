// spellbook:owned by persistence. Edits are lost: spellbook sync writes this file again (template .sorcerer/spellbook/generators/persistence/templates/rows.rs.dt, inputs in .sorcerer/spellbook/owned.toml).
//! The rows of one checklist: a struct per table, a field per column as the migration made
//! them, and the functions that turn a `Checklist` into rows and back. Every function here is
//! written from the model and the approved tables: one per table and one per value kept inside a
//! row, each calling the functions of what it holds.
//!
//! If this does not build after the root changed, it is because this file follows the tables
//! approved for the model as it was (`spellbook status` says so too). Running the storage step
//! again (Persistence, for Checklist) does not mend it yet: it stops on `ports/checklist_repo.rs`,
//! which is already there. Until it does, add the column by hand here, to the migration and to
//! the SQL of `sqlite_checklist_repo.rs` (the pack's README, "Known limits of the rows file").

use crate::features::checklists::domain::checklist::*;
use crate::shared::repo::RepoError;

use crate::features::tags::domain::tag::TagId;

// The key of a row whose part has no id of its own: `to_rows` makes a fresh one for each such row
// on every save (`RowId::new()`), and the rows under it carry it as their parent. Stored as text,
// like every id.
crate::id_newtype!(RowId);

/// A row of `checklists`: one Checklist.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct ChecklistRow {
    pub id: ChecklistId,
    pub title: String,
    pub tag_id: TagId,
}

/// A row of `sections`: one Section, under its row of `checklists`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct SectionRow {
    pub id: SectionId,
    pub checklist_id: ChecklistId,
    pub position: i64,
    pub heading: String,
    pub note: Option<String>,
    pub time_box_present: bool,
    pub time_box_minutes: Option<i64>,
    pub time_box_strict: Option<bool>,
}

/// A row of `section_keywords`: one value of the list, under its row of `sections`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct SectionKeywordsRow {
    pub id: RowId,
    pub section_id: SectionId,
    pub position: i64,
    pub value: String,
}

/// A row of `actions`: one Action, under its row of `sections`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct ActionRow {
    pub id: RowId,
    pub section_id: SectionId,
    pub position: i64,
    pub text: String,
    pub check: String,
    pub needs_kind: String,
    pub needs_work_of_tag_id: Option<TagId>,
    pub needs_supplies_amount_count: Option<i64>,
    pub needs_supplies_amount_unit: Option<String>,
}

/// Every row of one checklist, a field per table, parents first: the root's row, then each
/// part's rows in the order `to_rows` walks them.
#[derive(Debug, Clone, PartialEq)]
pub struct ChecklistRows {
    pub checklists: ChecklistRow,
    pub sections: Vec<SectionRow>,
    pub section_keywords: Vec<SectionKeywordsRow>,
    pub actions: Vec<ActionRow>,
}

/// The rows of one checklist: its root's row, then every part's row, parents first and each
/// list in its order. A part's row carries its parent's key and, in a list, its place from 0
/// (`position_of`).
pub fn to_rows(checklist: &Checklist) -> ChecklistRows {
    let key = checklist.id;
    let mut rows = ChecklistRows {
        checklists: checklists_row(checklist, key),
        sections: Vec::new(),
        section_keywords: Vec::new(),
        actions: Vec::new(),
    };
    add_checklists_parts(&mut rows, checklist, key);
    rows
}

/// Adds the rows of everything one Checklist holds, under its key: each list item at its
/// place.
fn add_checklists_parts(rows: &mut ChecklistRows, value: &Checklist, key: ChecklistId) {
    for (index, item) in value.sections.iter().enumerate() {
        add_sections(rows, item, key, position_of(index));
    }
}

/// The row of `checklists` that holds one Checklist: each column from its field, and
/// a value kept inside the row from its parts.
fn checklists_row(value: &Checklist, key: ChecklistId) -> ChecklistRow {
    ChecklistRow {
        id: key,
        title: value.title.to_owned(),
        tag_id: value.tag.to_owned(),
    }
}

/// Adds the row of one Section to `sections`, under its parent's key,
/// at its place in the list. Then the rows of what it holds.
fn add_sections(rows: &mut ChecklistRows, value: &Section, parent: ChecklistId, position: i64) {
    let key = value.id;
    rows.sections
        .push(sections_row(value, key, parent, position));
    add_sections_parts(rows, value, key);
}

/// Adds the rows of everything one Section holds, under its key: each list item at its
/// place.
fn add_sections_parts(rows: &mut ChecklistRows, value: &Section, key: SectionId) {
    for (index, item) in value.keywords.iter().enumerate() {
        add_section_keywords(rows, item, key, position_of(index));
    }
    for (index, item) in value.actions.iter().enumerate() {
        add_actions(rows, item, key, position_of(index));
    }
}

/// The row of `sections` that holds one Section: each column from its field, and
/// a value kept inside the row from its parts.
fn sections_row(value: &Section, key: SectionId, parent: ChecklistId, position: i64) -> SectionRow {
    let its_time_box = value.time_box.as_ref();
    SectionRow {
        id: key,
        checklist_id: parent,
        position,
        heading: value.heading.to_owned(),
        note: value.note.to_owned(),
        time_box_present: its_time_box.is_some(),
        time_box_minutes: its_time_box.map(|it| i64::from(it.minutes)),
        time_box_strict: its_time_box.map(|it| it.strict.to_owned()),
    }
}

/// Adds the row of one value to `section_keywords`, under its parent's key,
/// at its place in the list.
fn add_section_keywords(
    rows: &mut ChecklistRows,
    value: &String,
    parent: SectionId,
    position: i64,
) {
    let key = RowId::new();
    rows.section_keywords
        .push(section_keywords_row(value, key, parent, position));
}

/// The row of `section_keywords` that holds one value of the list: each column from its field, and
/// a value kept inside the row from its parts.
fn section_keywords_row(
    value: &String,
    key: RowId,
    parent: SectionId,
    position: i64,
) -> SectionKeywordsRow {
    SectionKeywordsRow {
        id: key,
        section_id: parent,
        position,
        value: value.to_owned(),
    }
}

/// Adds the row of one Action to `actions`, under its parent's key,
/// at its place in the list.
fn add_actions(rows: &mut ChecklistRows, value: &Action, parent: SectionId, position: i64) {
    let key = RowId::new();
    rows.actions.push(actions_row(value, key, parent, position));
}

/// The row of `actions` that holds one Action: each column from its field, and
/// a value kept inside the row from its parts.
fn actions_row(value: &Action, key: RowId, parent: SectionId, position: i64) -> ActionRow {
    let its_needs = &value.needs;
    let its_needs_amount = match its_needs {
        Needs::Supplies { amount: it, .. } => Some(it),
        _ => None,
    };
    ActionRow {
        id: key,
        section_id: parent,
        position,
        text: value.text.to_owned(),
        check: match value.check {
            Check::ByEye => "ByEye",
            Check::Measured => "Measured",
        }
        .to_owned(),
        needs_kind: match its_needs {
            Needs::Ready => "Ready",
            Needs::WorkOf { .. } => "WorkOf",
            Needs::Supplies { .. } => "Supplies",
        }
        .to_owned(),
        needs_work_of_tag_id: match its_needs {
            Needs::WorkOf { tag: it, .. } => Some(it.to_owned()),
            _ => None,
        },
        needs_supplies_amount_count: its_needs_amount.map(|it| i64::from(it.count)),
        needs_supplies_amount_unit: its_needs_amount.map(|it| {
            match it.unit {
                Unit::Pieces => "Pieces",
                Unit::Boxes => "Boxes",
            }
            .to_owned()
        }),
    }
}

/// The checklist the rows hold, built back with struct literals. A part whose parent row is
/// missing, a list whose positions are not 0, 1, 2, …, a value kept in a table of its own with no
/// row or two, or a stored value that does not read as its field's type is `RepoError::Corrupt`,
/// naming the table and the row.
///
/// If this does not build after the root changed, a field added to `Checklist` waits for its
/// column: a struct literal names every field (the head of this file says what to do).
pub fn from_rows(rows: ChecklistRows) -> Result<Checklist, RepoError> {
    parents_are_there(&rows)?;
    checklists_value(&rows.checklists, &rows)
}

/// Every part's row points at a row of its parent's table. The first that does not is
/// `RepoError::Corrupt`, naming the row, its parent column and the parent's table.
///
/// Example: `sets 0192f0c1-…: entry_id 0192f0c2-… is no row of entries`.
fn parents_are_there(rows: &ChecklistRows) -> Result<(), RepoError> {
    for row in &rows.sections {
        if row.checklist_id != rows.checklists.id {
            return Err(RepoError::Corrupt(format!(
                "sections {}: checklist_id {} is no row of checklists",
                row.id, row.checklist_id
            )));
        }
    }
    for row in &rows.section_keywords {
        if !rows
            .sections
            .iter()
            .any(|parent| parent.id == row.section_id)
        {
            return Err(RepoError::Corrupt(format!(
                "section_keywords {}: section_id {} is no row of sections",
                row.id, row.section_id
            )));
        }
    }
    for row in &rows.actions {
        if !rows
            .sections
            .iter()
            .any(|parent| parent.id == row.section_id)
        {
            return Err(RepoError::Corrupt(format!(
                "actions {}: section_id {} is no row of sections",
                row.id, row.section_id
            )));
        }
    }
    Ok(())
}

/// One parent's rows sorted by position, when the positions are 0, 1, 2, … A gap or a repeat is
/// `RepoError::Corrupt`, naming the table and the parent.
///
/// Example: `sets of 0192…: position 1 is missing or repeated`.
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

/// The Checklist one row of `checklists` holds. What it holds comes
/// from the rows of its parts.
fn checklists_value(row: &ChecklistRow, rows: &ChecklistRows) -> Result<Checklist, RepoError> {
    Ok(Checklist {
        id: row.id.to_owned(),
        title: row.title.to_owned(),
        tag: row.tag_id.to_owned(),
        sections: sections_of(row.id, rows)?,
    })
}

/// The sections of one Checklist, from its rows in `sections`,
/// in their order.
fn sections_of(parent: ChecklistId, rows: &ChecklistRows) -> Result<Vec<Section>, RepoError> {
    let own = rows
        .sections
        .iter()
        .filter(|row| row.checklist_id == parent)
        .collect();
    in_order("sections", parent, own, |row| row.position)?
        .into_iter()
        .map(|row| sections_value(row, rows))
        .collect()
}

/// The Section one row of `sections` holds. What it holds comes
/// from the rows of its parts.
fn sections_value(row: &SectionRow, rows: &ChecklistRows) -> Result<Section, RepoError> {
    Ok(Section {
        id: row.id.to_owned(),
        heading: row.heading.to_owned(),
        note: row.note.to_owned(),
        keywords: section_keywords_of(row.id, rows)?,
        time_box: time_box_in_sections(row)?,
        actions: actions_of(row.id, rows)?,
    })
}

/// The time_box kept inside a row of `sections`, from its columns: none when
/// its presence column says it is not there.
fn time_box_in_sections(row: &SectionRow) -> Result<Option<TimeBox>, RepoError> {
    if !row.time_box_present {
        return Ok(None);
    }
    Ok(Some(TimeBox {
        minutes: match row
            .time_box_minutes
            .map(|value| (value, u32::try_from(value)))
        {
            Some((_, Ok(value))) => value,
            Some((value, Err(_))) => {
                return Err(RepoError::Corrupt(format!(
                    "sections {}: time_box_minutes {} is not a u32",
                    row.id, value
                )));
            }
            None => {
                return Err(RepoError::Corrupt(format!(
                    "sections {}: time_box_minutes is empty",
                    row.id
                )));
            }
        },
        strict: match row.time_box_strict.to_owned() {
            Some(value) => value,
            None => {
                return Err(RepoError::Corrupt(format!(
                    "sections {}: time_box_strict is empty",
                    row.id
                )));
            }
        },
    }))
}

/// The keywords of one Section, from its rows in `section_keywords`,
/// in their order.
fn section_keywords_of(parent: SectionId, rows: &ChecklistRows) -> Result<Vec<String>, RepoError> {
    let own = rows
        .section_keywords
        .iter()
        .filter(|row| row.section_id == parent)
        .collect();
    in_order("section_keywords", parent, own, |row| row.position)?
        .into_iter()
        .map(section_keywords_value)
        .collect()
}

/// The value one row of `section_keywords` holds.
fn section_keywords_value(row: &SectionKeywordsRow) -> Result<String, RepoError> {
    let value = row.value.to_owned();
    Ok(value)
}

/// The actions of one Section, from its rows in `actions`,
/// in their order.
fn actions_of(parent: SectionId, rows: &ChecklistRows) -> Result<Vec<Action>, RepoError> {
    let own = rows
        .actions
        .iter()
        .filter(|row| row.section_id == parent)
        .collect();
    in_order("actions", parent, own, |row| row.position)?
        .into_iter()
        .map(actions_value)
        .collect()
}

/// The Action one row of `actions` holds.
fn actions_value(row: &ActionRow) -> Result<Action, RepoError> {
    Ok(Action {
        text: row.text.to_owned(),
        check: match row.check.as_str() {
            "ByEye" => Check::ByEye,
            "Measured" => Check::Measured,
            other => {
                return Err(RepoError::Corrupt(format!(
                    "actions {}: check {other} is not a Check",
                    row.id
                )));
            }
        },
        needs: needs_in_actions(row)?,
    })
}

/// The needs kept inside a row of `actions`: the variant its kind column names,
/// from that variant's columns.
fn needs_in_actions(row: &ActionRow) -> Result<Needs, RepoError> {
    match row.needs_kind.as_str() {
        "Ready" => Ok(Needs::Ready),
        "WorkOf" => Ok(Needs::WorkOf {
            tag: match row.needs_work_of_tag_id.to_owned() {
                Some(value) => value,
                None => {
                    return Err(RepoError::Corrupt(format!(
                        "actions {}: needs_work_of_tag_id is empty",
                        row.id
                    )));
                }
            },
        }),
        "Supplies" => Ok(Needs::Supplies {
            amount: needs_amount_in_actions(row)?,
        }),
        other => Err(RepoError::Corrupt(format!(
            "actions {}: needs_kind {other} is not a Needs",
            row.id
        ))),
    }
}

/// The needs.Supplies.amount kept inside a row of `actions`, from its columns.
fn needs_amount_in_actions(row: &ActionRow) -> Result<Amount, RepoError> {
    Ok(Amount {
        count: match row
            .needs_supplies_amount_count
            .map(|value| (value, u32::try_from(value)))
        {
            Some((_, Ok(value))) => value,
            Some((value, Err(_))) => {
                return Err(RepoError::Corrupt(format!(
                    "actions {}: needs_supplies_amount_count {} is not a u32",
                    row.id, value
                )));
            }
            None => {
                return Err(RepoError::Corrupt(format!(
                    "actions {}: needs_supplies_amount_count is empty",
                    row.id
                )));
            }
        },
        unit: match row.needs_supplies_amount_unit.as_deref() {
            Some("Pieces") => Unit::Pieces,
            Some("Boxes") => Unit::Boxes,
            Some(other) => {
                return Err(RepoError::Corrupt(format!(
                    "actions {}: needs_supplies_amount_unit {other} is not a Unit",
                    row.id
                )));
            }
            None => {
                return Err(RepoError::Corrupt(format!(
                    "actions {}: needs_supplies_amount_unit is empty",
                    row.id
                )));
            }
        },
    })
}

/// A list index as the position column keeps it, for `to_rows` and for the order `from_rows`
/// checks. No list holds more than `i64::MAX` items, so the fallback is never taken.
///
/// Example: the third item of a list, index 2, has position `2`.
pub fn position_of(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}

/// One checklist that uses every part of the model, for the tests: three items in each
/// list and parts at every level. Down a list, the first item sets every optional value; the
/// second keeps its optional parts but leaves their optional fields empty; the third leaves its
/// optional parts empty. An enum takes its variants in turn down a list.
/// Checklist is shared, so it has no owner; each reference is an id the caller has stored.
#[cfg(test)]
pub fn full_sample(checklist_tag: TagId, needs_work_of_tag: TagId) -> Checklist {
    Sample {
        checklist_tag,
        needs_work_of_tag,
        place: 0,
    }
    .checklists()
}

/// What `full_sample` builds from: the ids it was given, and the place of the
/// item being built in its list (0 for the first).
#[cfg(test)]
#[derive(Clone, Copy)]
struct Sample {
    checklist_tag: TagId,
    needs_work_of_tag: TagId,
    place: usize,
}

#[cfg(test)]
impl Sample {
    /// The sample of the next item of a list: the second leaves optional fields empty, the third
    /// optional parts too, and each item takes the next variant of an enum.
    fn later(self) -> Sample {
        Sample {
            place: self.place + 1,
            ..self
        }
    }

    /// A sample Checklist for `checklists`.
    fn checklists(self) -> Checklist {
        Checklist {
            id: ChecklistId::new(),
            title: crate::shared::test::sample_text(),
            tag: self.checklist_tag,
            sections: vec![
                self.sections(),
                self.later().sections(),
                self.later().later().sections(),
            ],
        }
    }

    /// A sample Section for `sections`.
    fn sections(self) -> Section {
        Section {
            id: SectionId::new(),
            heading: crate::shared::test::sample_text(),
            note: if self.place == 0 {
                Some(crate::shared::test::sample_text())
            } else {
                None
            },
            keywords: vec![
                self.section_keywords(),
                self.later().section_keywords(),
                self.later().later().section_keywords(),
            ],
            time_box: if self.place == 2 {
                None
            } else {
                Some(self.time_box_in_sections())
            },
            actions: vec![
                self.actions(),
                self.later().actions(),
                self.later().later().actions(),
            ],
        }
    }

    /// A sample TimeBox for the time_box kept inside a row of `sections`.
    fn time_box_in_sections(self) -> TimeBox {
        TimeBox {
            minutes: 5,
            strict: true,
        }
    }

    /// A sample value for `section_keywords`.
    fn section_keywords(self) -> String {
        crate::shared::test::sample_text()
    }

    /// A sample Action for `actions`.
    fn actions(self) -> Action {
        Action {
            text: crate::shared::test::sample_text(),
            check: Check::ByEye,
            needs: self.needs_in_actions(),
        }
    }

    /// A sample Needs for the needs kept inside a row of `actions`.
    fn needs_in_actions(self) -> Needs {
        match self.place + 1 {
            1 => Needs::Ready,
            2 => Needs::WorkOf {
                tag: self.needs_work_of_tag,
            },
            3 => Needs::Supplies {
                amount: self.needs_amount_in_actions(),
            },
            _ => Needs::Ready,
        }
    }

    /// A sample Amount for the needs.Supplies.amount kept inside a row of `actions`.
    fn needs_amount_in_actions(self) -> Amount {
        Amount {
            count: 5,
            unit: Unit::Pieces,
        }
    }
}

/// The same checklist with the last item of each of the root's lists taken off, and every
/// part under that item: a smaller one to save over the first, for the tests that a save replaces
/// the parts.
///
/// Example: a list of items `a`, `b` and `c` comes back as `a` and `b`, and the parts of `c` are
/// gone with it.
#[cfg(test)]
pub fn with_last_items_removed(checklist: &Checklist) -> Result<Checklist, RepoError> {
    let rows = to_rows(checklist);
    let sections = rows.sections[..rows.sections.len().saturating_sub(1)].to_vec();
    let section_keywords = rows
        .section_keywords
        .into_iter()
        .filter(|row| sections.iter().any(|parent| parent.id == row.section_id))
        .collect::<Vec<_>>();
    let actions = rows
        .actions
        .into_iter()
        .filter(|row| sections.iter().any(|parent| parent.id == row.section_id))
        .collect::<Vec<_>>();
    from_rows(ChecklistRows {
        checklists: rows.checklists,
        sections,
        section_keywords,
        actions,
    })
}

/// The same checklist under a fresh id: its parts' rows move with it, and a part with an id
/// of its own keeps that id. For the tests that one part cannot be in two checklists.
#[cfg(test)]
pub fn copy_with_a_new_id(checklist: &Checklist) -> Result<Checklist, RepoError> {
    let mut rows = to_rows(checklist);
    let id = ChecklistId::new();
    rows.checklists.id = id;
    for row in &mut rows.sections {
        row.checklist_id = id;
    }
    from_rows(rows)
}

#[cfg(test)]
#[path = "checklist_rows_test.rs"]
mod tests;
