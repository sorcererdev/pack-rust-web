// spellbook:owned by persistence. Edits are lost: spellbook sync writes this file again (template .sorcerer/spellbook/generators/persistence/templates/rows.rs.dt, inputs in .sorcerer/spellbook/owned.toml).
//! The rows of one todo list: a struct per table, a field per column as the migration made
//! them, and the functions that turn a `TodoList` into rows and back. Every function here is
//! written from the model and the approved tables: one per table and one per value kept inside a
//! row, each calling the functions of what it holds.
//!
//! If this does not build after the root changed, it is because this file follows the tables
//! approved for the model as it was (`spellbook status` says so too). Running the storage step
//! again (Persistence, for TodoList) does not mend it yet: it stops on `ports/todo_list_repo.rs`,
//! which is already there. Until it does, add the column by hand here, to the migration and to
//! the SQL of `sqlite_todo_list_repo.rs` (the pack's README, "Known limits of the rows file").

use crate::features::accounts::domain::user::UserId;
use time::Date;

use crate::features::todos::domain::todo_list::*;
use crate::shared::repo::RepoError;

use crate::features::tags::domain::tag::TagId;

// The key of a row whose part has no id of its own: `to_rows` makes a fresh one for each such row
// on every save (`RowId::new()`), and the rows under it carry it as their parent. Stored as text,
// like every id.
crate::id_newtype!(RowId);

/// A row of `todo_lists`: one TodoList.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct TodoListRow {
    pub id: TodoListId,
    pub owner_id: UserId,
    pub title: String,
    pub due_on: Option<Date>,
    pub tag_id: TagId,
}

/// A row of `items`: one Item, under its row of `todo_lists`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct ItemRow {
    pub id: ItemId,
    pub list_id: TodoListId,
    pub position: i64,
    pub text: String,
    pub done: bool,
    pub blocker_kind: Option<String>,
    pub blocker_until_day: Option<Date>,
    pub blocker_waiting_on_tag_id: Option<TagId>,
    pub window_present: bool,
    pub window_note: Option<String>,
    pub window_span_from: Option<Date>,
    pub window_span_until: Option<Date>,
}

/// A row of `estimates`: one Estimate, under its row of `items`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct EstimateRow {
    pub id: RowId,
    pub item_id: ItemId,
    pub amount: i64,
    pub unit: String,
    pub category_id: TagId,
}

/// A row of `item_labels`: one value of the list, under its row of `items`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct ItemLabelsRow {
    pub id: RowId,
    pub item_id: ItemId,
    pub position: i64,
    pub value: String,
}

/// A row of `steps`: one Step, under its row of `items`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct StepRow {
    pub id: RowId,
    pub item_id: ItemId,
    pub position: i64,
    pub text: String,
    pub effort_amount: i64,
    pub effort_unit: String,
    pub hold_present: bool,
    pub hold_reason_kind: Option<String>,
    pub hold_reason_until_day: Option<Date>,
    pub hold_reason_waiting_on_tag_id: Option<TagId>,
    pub remark_present: bool,
    pub remark_text: Option<String>,
    pub remark_on: Option<Date>,
}

/// Every row of one todo list, a field per table, parents first: the root's row, then each
/// part's rows in the order `to_rows` walks them.
#[derive(Debug, Clone, PartialEq)]
pub struct TodoListRows {
    pub todo_lists: TodoListRow,
    pub items: Vec<ItemRow>,
    pub estimates: Vec<EstimateRow>,
    pub item_labels: Vec<ItemLabelsRow>,
    pub steps: Vec<StepRow>,
}

/// The rows of one todo list: its root's row, then every part's row, parents first and each
/// list in its order. A part's row carries its parent's key and, in a list, its place from 0
/// (`position_of`).
pub fn to_rows(todo_list: &TodoList) -> TodoListRows {
    let key = todo_list.id;
    let mut rows = TodoListRows {
        todo_lists: todo_lists_row(todo_list, key),
        items: Vec::new(),
        estimates: Vec::new(),
        item_labels: Vec::new(),
        steps: Vec::new(),
    };
    add_todo_lists_parts(&mut rows, todo_list, key);
    rows
}

/// Adds the rows of everything one TodoList holds, under its key: each list item at its
/// place.
fn add_todo_lists_parts(rows: &mut TodoListRows, value: &TodoList, key: TodoListId) {
    for (index, item) in value.items.iter().enumerate() {
        add_items(rows, item, key, position_of(index));
    }
}

/// The row of `todo_lists` that holds one TodoList: each column from its field, and
/// a value kept inside the row from its parts.
fn todo_lists_row(value: &TodoList, key: TodoListId) -> TodoListRow {
    TodoListRow {
        id: key,
        owner_id: value.owner.to_owned(),
        title: value.title.to_owned(),
        due_on: value.due_on.to_owned(),
        tag_id: value.tag.to_owned(),
    }
}

/// Adds the row of one Item to `items`, under its parent's key,
/// at its place in the list. Then the rows of what it holds.
fn add_items(rows: &mut TodoListRows, value: &Item, parent: TodoListId, position: i64) {
    let key = value.id;
    rows.items.push(items_row(value, key, parent, position));
    add_items_parts(rows, value, key);
}

/// Adds the rows of everything one Item holds, under its key: each list item at its
/// place.
fn add_items_parts(rows: &mut TodoListRows, value: &Item, key: ItemId) {
    if let Some(item) = &value.estimate {
        add_estimates(rows, item, key);
    }
    for (index, item) in value.labels.iter().enumerate() {
        add_item_labels(rows, item, key, position_of(index));
    }
    for (index, item) in value.steps.iter().enumerate() {
        add_steps(rows, item, key, position_of(index));
    }
}

/// The row of `items` that holds one Item: each column from its field, and
/// a value kept inside the row from its parts.
fn items_row(value: &Item, key: ItemId, parent: TodoListId, position: i64) -> ItemRow {
    let its_blocker = value.blocker.as_ref();
    let its_window = value.window.as_ref();
    let its_window_span = its_window.map(|it| &it.span);
    ItemRow {
        id: key,
        list_id: parent,
        position,
        text: value.text.to_owned(),
        done: value.done.to_owned(),
        blocker_kind: its_blocker.map(|it| {
            match it {
                Blocker::Until { .. } => "Until",
                Blocker::WaitingOn { .. } => "WaitingOn",
            }
            .to_owned()
        }),
        blocker_until_day: match its_blocker {
            Some(Blocker::Until { day: it, .. }) => Some(it.to_owned()),
            _ => None,
        },
        blocker_waiting_on_tag_id: match its_blocker {
            Some(Blocker::WaitingOn { tag: it, .. }) => Some(it.to_owned()),
            _ => None,
        },
        window_present: its_window.is_some(),
        window_note: its_window.and_then(|it| it.note.to_owned()),
        window_span_from: its_window_span.map(|it| it.from.to_owned()),
        window_span_until: its_window_span.and_then(|it| it.until.to_owned()),
    }
}

/// Adds the row of one Estimate to `estimates`, under its parent's key.
fn add_estimates(rows: &mut TodoListRows, value: &Estimate, parent: ItemId) {
    let key = RowId::new();
    rows.estimates.push(estimates_row(value, key, parent));
}

/// The row of `estimates` that holds one Estimate: each column from its field, and
/// a value kept inside the row from its parts.
fn estimates_row(value: &Estimate, key: RowId, parent: ItemId) -> EstimateRow {
    EstimateRow {
        id: key,
        item_id: parent,
        amount: i64::from(value.amount),
        unit: match value.unit {
            TimeUnit::Minutes => "Minutes",
            TimeUnit::Hours => "Hours",
        }
        .to_owned(),
        category_id: value.category.to_owned(),
    }
}

/// Adds the row of one value to `item_labels`, under its parent's key,
/// at its place in the list.
fn add_item_labels(rows: &mut TodoListRows, value: &String, parent: ItemId, position: i64) {
    let key = RowId::new();
    rows.item_labels
        .push(item_labels_row(value, key, parent, position));
}

/// The row of `item_labels` that holds one value of the list: each column from its field, and
/// a value kept inside the row from its parts.
fn item_labels_row(value: &String, key: RowId, parent: ItemId, position: i64) -> ItemLabelsRow {
    ItemLabelsRow {
        id: key,
        item_id: parent,
        position,
        value: value.to_owned(),
    }
}

/// Adds the row of one Step to `steps`, under its parent's key,
/// at its place in the list.
fn add_steps(rows: &mut TodoListRows, value: &Step, parent: ItemId, position: i64) {
    let key = RowId::new();
    rows.steps.push(steps_row(value, key, parent, position));
}

/// The row of `steps` that holds one Step: each column from its field, and
/// a value kept inside the row from its parts.
fn steps_row(value: &Step, key: RowId, parent: ItemId, position: i64) -> StepRow {
    let its_effort = &value.effort;
    let its_hold = value.hold.as_ref();
    let its_hold_reason = its_hold.map(|it| &it.reason);
    let its_remark = value.remark.as_ref();
    StepRow {
        id: key,
        item_id: parent,
        position,
        text: value.text.to_owned(),
        effort_amount: i64::from(its_effort.amount),
        effort_unit: match its_effort.unit {
            TimeUnit::Minutes => "Minutes",
            TimeUnit::Hours => "Hours",
        }
        .to_owned(),
        hold_present: its_hold.is_some(),
        hold_reason_kind: its_hold_reason.map(|it| {
            match it {
                Blocker::Until { .. } => "Until",
                Blocker::WaitingOn { .. } => "WaitingOn",
            }
            .to_owned()
        }),
        hold_reason_until_day: match its_hold_reason {
            Some(Blocker::Until { day: it, .. }) => Some(it.to_owned()),
            _ => None,
        },
        hold_reason_waiting_on_tag_id: match its_hold_reason {
            Some(Blocker::WaitingOn { tag: it, .. }) => Some(it.to_owned()),
            _ => None,
        },
        remark_present: its_remark.is_some(),
        remark_text: its_remark.and_then(|it| it.text.to_owned()),
        remark_on: its_remark.and_then(|it| it.on.to_owned()),
    }
}

/// The todo list the rows hold, built back with struct literals. A part whose parent row is
/// missing, a list whose positions are not 0, 1, 2, …, a value kept in a table of its own with no
/// row or two, or a stored value that does not read as its field's type is `RepoError::Corrupt`,
/// naming the table and the row.
///
/// If this does not build after the root changed, a field added to `TodoList` waits for its
/// column: a struct literal names every field (the head of this file says what to do).
pub fn from_rows(rows: TodoListRows) -> Result<TodoList, RepoError> {
    parents_are_there(&rows)?;
    todo_lists_value(&rows.todo_lists, &rows)
}

/// Every part's row points at a row of its parent's table. The first that does not is
/// `RepoError::Corrupt`, naming the row, its parent column and the parent's table.
///
/// Example: `sets 0192f0c1-…: entry_id 0192f0c2-… is no row of entries`.
fn parents_are_there(rows: &TodoListRows) -> Result<(), RepoError> {
    for row in &rows.items {
        if row.list_id != rows.todo_lists.id {
            return Err(RepoError::Corrupt(format!(
                "items {}: list_id {} is no row of todo_lists",
                row.id, row.list_id
            )));
        }
    }
    for row in &rows.estimates {
        if !rows.items.iter().any(|parent| parent.id == row.item_id) {
            return Err(RepoError::Corrupt(format!(
                "estimates {}: item_id {} is no row of items",
                row.id, row.item_id
            )));
        }
    }
    for row in &rows.item_labels {
        if !rows.items.iter().any(|parent| parent.id == row.item_id) {
            return Err(RepoError::Corrupt(format!(
                "item_labels {}: item_id {} is no row of items",
                row.id, row.item_id
            )));
        }
    }
    for row in &rows.steps {
        if !rows.items.iter().any(|parent| parent.id == row.item_id) {
            return Err(RepoError::Corrupt(format!(
                "steps {}: item_id {} is no row of items",
                row.id, row.item_id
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

/// The TodoList one row of `todo_lists` holds. What it holds comes
/// from the rows of its parts.
fn todo_lists_value(row: &TodoListRow, rows: &TodoListRows) -> Result<TodoList, RepoError> {
    Ok(TodoList {
        id: row.id.to_owned(),
        owner: row.owner_id.to_owned(),
        title: row.title.to_owned(),
        due_on: row.due_on.to_owned(),
        tag: row.tag_id.to_owned(),
        items: items_of(row.id, rows)?,
    })
}

/// The items of one TodoList, from its rows in `items`,
/// in their order.
fn items_of(parent: TodoListId, rows: &TodoListRows) -> Result<Vec<Item>, RepoError> {
    let own = rows
        .items
        .iter()
        .filter(|row| row.list_id == parent)
        .collect();
    in_order("items", parent, own, |row| row.position)?
        .into_iter()
        .map(|row| items_value(row, rows))
        .collect()
}

/// The Item one row of `items` holds. What it holds comes
/// from the rows of its parts.
fn items_value(row: &ItemRow, rows: &TodoListRows) -> Result<Item, RepoError> {
    Ok(Item {
        id: row.id.to_owned(),
        text: row.text.to_owned(),
        done: row.done.to_owned(),
        estimate: estimates_of(row.id, rows)?,
        blocker: blocker_in_items(row)?,
        window: window_in_items(row)?,
        labels: item_labels_of(row.id, rows)?,
        steps: steps_of(row.id, rows)?,
    })
}

/// The blocker kept inside a row of `items`: the variant its kind column names,
/// from that variant's columns.
fn blocker_in_items(row: &ItemRow) -> Result<Option<Blocker>, RepoError> {
    match row.blocker_kind.as_deref() {
        None => Ok(None),
        Some("Until") => Ok(Some(Blocker::Until {
            day: match row.blocker_until_day.to_owned() {
                Some(value) => value,
                None => {
                    return Err(RepoError::Corrupt(format!(
                        "items {}: blocker_until_day is empty",
                        row.id
                    )));
                }
            },
        })),
        Some("WaitingOn") => Ok(Some(Blocker::WaitingOn {
            tag: match row.blocker_waiting_on_tag_id.to_owned() {
                Some(value) => value,
                None => {
                    return Err(RepoError::Corrupt(format!(
                        "items {}: blocker_waiting_on_tag_id is empty",
                        row.id
                    )));
                }
            },
        })),
        Some(other) => Err(RepoError::Corrupt(format!(
            "items {}: blocker_kind {other} is not a Blocker",
            row.id
        ))),
    }
}

/// The window kept inside a row of `items`, from its columns: none when
/// its presence column says it is not there.
fn window_in_items(row: &ItemRow) -> Result<Option<Window>, RepoError> {
    if !row.window_present {
        return Ok(None);
    }
    Ok(Some(Window {
        note: row.window_note.to_owned(),
        span: window_span_in_items(row)?,
    }))
}

/// The window.span kept inside a row of `items`, from its columns.
fn window_span_in_items(row: &ItemRow) -> Result<Span, RepoError> {
    Ok(Span {
        from: match row.window_span_from.to_owned() {
            Some(value) => value,
            None => {
                return Err(RepoError::Corrupt(format!(
                    "items {}: window_span_from is empty",
                    row.id
                )));
            }
        },
        until: row.window_span_until.to_owned(),
    })
}

/// The estimate of one Item, from its rows in `estimates`.
fn estimates_of(parent: ItemId, rows: &TodoListRows) -> Result<Option<Estimate>, RepoError> {
    let mut own = rows.estimates.iter().filter(|row| row.item_id == parent);
    match (own.next(), own.next()) {
        (None, _) => Ok(None),
        (Some(row), None) => estimates_value(row).map(Some),
        (Some(_), Some(_)) => Err(RepoError::Corrupt(format!(
            "estimates of {parent}: more than one row"
        ))),
    }
}

/// The Estimate one row of `estimates` holds.
fn estimates_value(row: &EstimateRow) -> Result<Estimate, RepoError> {
    Ok(Estimate {
        amount: match u32::try_from(row.amount) {
            Ok(value) => value,
            Err(_) => {
                return Err(RepoError::Corrupt(format!(
                    "estimates {}: amount {} is not a u32",
                    row.id, row.amount
                )));
            }
        },
        unit: match row.unit.as_str() {
            "Minutes" => TimeUnit::Minutes,
            "Hours" => TimeUnit::Hours,
            other => {
                return Err(RepoError::Corrupt(format!(
                    "estimates {}: unit {other} is not a TimeUnit",
                    row.id
                )));
            }
        },
        category: row.category_id.to_owned(),
    })
}

/// The labels of one Item, from its rows in `item_labels`,
/// in their order.
fn item_labels_of(parent: ItemId, rows: &TodoListRows) -> Result<Vec<String>, RepoError> {
    let own = rows
        .item_labels
        .iter()
        .filter(|row| row.item_id == parent)
        .collect();
    in_order("item_labels", parent, own, |row| row.position)?
        .into_iter()
        .map(item_labels_value)
        .collect()
}

/// The value one row of `item_labels` holds.
fn item_labels_value(row: &ItemLabelsRow) -> Result<String, RepoError> {
    let value = row.value.to_owned();
    Ok(value)
}

/// The steps of one Item, from its rows in `steps`,
/// in their order.
fn steps_of(parent: ItemId, rows: &TodoListRows) -> Result<Vec<Step>, RepoError> {
    let own = rows
        .steps
        .iter()
        .filter(|row| row.item_id == parent)
        .collect();
    in_order("steps", parent, own, |row| row.position)?
        .into_iter()
        .map(steps_value)
        .collect()
}

/// The Step one row of `steps` holds.
fn steps_value(row: &StepRow) -> Result<Step, RepoError> {
    Ok(Step {
        text: row.text.to_owned(),
        effort: effort_in_steps(row)?,
        hold: hold_in_steps(row)?,
        remark: remark_in_steps(row)?,
    })
}

/// The effort kept inside a row of `steps`, from its columns.
fn effort_in_steps(row: &StepRow) -> Result<Effort, RepoError> {
    Ok(Effort {
        amount: match u32::try_from(row.effort_amount) {
            Ok(value) => value,
            Err(_) => {
                return Err(RepoError::Corrupt(format!(
                    "steps {}: effort_amount {} is not a u32",
                    row.id, row.effort_amount
                )));
            }
        },
        unit: match row.effort_unit.as_str() {
            "Minutes" => TimeUnit::Minutes,
            "Hours" => TimeUnit::Hours,
            other => {
                return Err(RepoError::Corrupt(format!(
                    "steps {}: effort_unit {other} is not a TimeUnit",
                    row.id
                )));
            }
        },
    })
}

/// The hold kept inside a row of `steps`, from its columns: none when
/// its presence column says it is not there.
fn hold_in_steps(row: &StepRow) -> Result<Option<Hold>, RepoError> {
    if !row.hold_present {
        return Ok(None);
    }
    Ok(Some(Hold {
        reason: hold_reason_in_steps(row)?,
    }))
}

/// The hold.reason kept inside a row of `steps`: the variant its kind column names,
/// from that variant's columns.
fn hold_reason_in_steps(row: &StepRow) -> Result<Blocker, RepoError> {
    match row.hold_reason_kind.as_deref() {
        None => Err(RepoError::Corrupt(format!(
            "steps {}: hold_reason_kind is empty",
            row.id
        ))),
        Some("Until") => Ok(Blocker::Until {
            day: match row.hold_reason_until_day.to_owned() {
                Some(value) => value,
                None => {
                    return Err(RepoError::Corrupt(format!(
                        "steps {}: hold_reason_until_day is empty",
                        row.id
                    )));
                }
            },
        }),
        Some("WaitingOn") => Ok(Blocker::WaitingOn {
            tag: match row.hold_reason_waiting_on_tag_id.to_owned() {
                Some(value) => value,
                None => {
                    return Err(RepoError::Corrupt(format!(
                        "steps {}: hold_reason_waiting_on_tag_id is empty",
                        row.id
                    )));
                }
            },
        }),
        Some(other) => Err(RepoError::Corrupt(format!(
            "steps {}: hold_reason_kind {other} is not a Blocker",
            row.id
        ))),
    }
}

/// The remark kept inside a row of `steps`, from its columns: none when
/// its presence column says it is not there.
fn remark_in_steps(row: &StepRow) -> Result<Option<Remark>, RepoError> {
    if !row.remark_present {
        return Ok(None);
    }
    Ok(Some(Remark {
        text: row.remark_text.to_owned(),
        on: row.remark_on.to_owned(),
    }))
}

/// A list index as the position column keeps it, for `to_rows` and for the order `from_rows`
/// checks. No list holds more than `i64::MAX` items, so the fallback is never taken.
///
/// Example: the third item of a list, index 2, has position `2`.
pub fn position_of(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}

/// One todo list that uses every part of the model, for the tests: three items in each
/// list and parts at every level. Down a list, the first item sets every optional value; the
/// second keeps its optional parts but leaves their optional fields empty; the third leaves its
/// optional parts empty. An enum takes its variants in turn down a list.
/// It belongs to `owner`; each reference is an id the caller has stored.
#[cfg(test)]
pub fn full_sample(
    owner: UserId,
    todo_list_tag: TagId,
    estimate_category: TagId,
    blocker_waiting_on_tag: TagId,
) -> TodoList {
    Sample {
        owner,
        todo_list_tag,
        estimate_category,
        blocker_waiting_on_tag,
        place: 0,
    }
    .todo_lists()
}

/// What `full_sample` builds from: the ids it was given, and the place of the
/// item being built in its list (0 for the first).
#[cfg(test)]
#[derive(Clone, Copy)]
struct Sample {
    owner: UserId,
    todo_list_tag: TagId,
    estimate_category: TagId,
    blocker_waiting_on_tag: TagId,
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

    /// A sample TodoList for `todo_lists`.
    fn todo_lists(self) -> TodoList {
        TodoList {
            id: TodoListId::new(),
            owner: self.owner,
            title: crate::shared::test::sample_text(),
            due_on: if self.place == 0 {
                Some(time::macros::date!(2026 - 11 - 27))
            } else {
                None
            },
            tag: self.todo_list_tag,
            items: vec![
                self.items(),
                self.later().items(),
                self.later().later().items(),
            ],
        }
    }

    /// A sample Item for `items`.
    fn items(self) -> Item {
        Item {
            id: ItemId::new(),
            text: crate::shared::test::sample_text(),
            done: true,
            estimate: if self.place == 2 {
                None
            } else {
                Some(self.estimates())
            },
            blocker: if self.place == 2 {
                None
            } else {
                Some(self.blocker_in_items())
            },
            window: if self.place == 2 {
                None
            } else {
                Some(self.window_in_items())
            },
            labels: vec![
                self.item_labels(),
                self.later().item_labels(),
                self.later().later().item_labels(),
            ],
            steps: vec![
                self.steps(),
                self.later().steps(),
                self.later().later().steps(),
            ],
        }
    }

    /// A sample Blocker for the blocker kept inside a row of `items`.
    fn blocker_in_items(self) -> Blocker {
        match self.place + 1 {
            1 => Blocker::Until {
                day: time::macros::date!(2026 - 11 - 27),
            },
            2 => Blocker::WaitingOn {
                tag: self.blocker_waiting_on_tag,
            },
            _ => Blocker::Until {
                day: time::macros::date!(2026 - 11 - 27),
            },
        }
    }

    /// A sample Window for the window kept inside a row of `items`.
    fn window_in_items(self) -> Window {
        Window {
            note: if self.place == 0 {
                Some(crate::shared::test::sample_text())
            } else {
                None
            },
            span: self.window_span_in_items(),
        }
    }

    /// A sample Span for the window.span kept inside a row of `items`.
    fn window_span_in_items(self) -> Span {
        Span {
            from: time::macros::date!(2026 - 11 - 27),
            until: if self.place == 0 {
                Some(time::macros::date!(2026 - 11 - 27))
            } else {
                None
            },
        }
    }

    /// A sample Estimate for `estimates`.
    fn estimates(self) -> Estimate {
        Estimate {
            amount: 5,
            unit: TimeUnit::Minutes,
            category: self.estimate_category,
        }
    }

    /// A sample value for `item_labels`.
    fn item_labels(self) -> String {
        crate::shared::test::sample_text()
    }

    /// A sample Step for `steps`.
    fn steps(self) -> Step {
        Step {
            text: crate::shared::test::sample_text(),
            effort: self.effort_in_steps(),
            hold: if self.place == 2 {
                None
            } else {
                Some(self.hold_in_steps())
            },
            remark: if self.place == 2 {
                None
            } else {
                Some(self.remark_in_steps())
            },
        }
    }

    /// A sample Effort for the effort kept inside a row of `steps`.
    fn effort_in_steps(self) -> Effort {
        Effort {
            amount: 5,
            unit: TimeUnit::Minutes,
        }
    }

    /// A sample Hold for the hold kept inside a row of `steps`.
    fn hold_in_steps(self) -> Hold {
        Hold {
            reason: self.hold_reason_in_steps(),
        }
    }

    /// A sample Blocker for the hold.reason kept inside a row of `steps`.
    fn hold_reason_in_steps(self) -> Blocker {
        match self.place + 1 {
            1 => Blocker::Until {
                day: time::macros::date!(2026 - 11 - 27),
            },
            2 => Blocker::WaitingOn {
                tag: self.blocker_waiting_on_tag,
            },
            _ => Blocker::Until {
                day: time::macros::date!(2026 - 11 - 27),
            },
        }
    }

    /// A sample Remark for the remark kept inside a row of `steps`.
    fn remark_in_steps(self) -> Remark {
        Remark {
            text: if self.place == 0 {
                Some(crate::shared::test::sample_text())
            } else {
                None
            },
            on: if self.place == 0 {
                Some(time::macros::date!(2026 - 11 - 27))
            } else {
                None
            },
        }
    }
}

/// The same todo list with the last item of each of the root's lists taken off, and every
/// part under that item: a smaller one to save over the first, for the tests that a save replaces
/// the parts.
///
/// Example: a list of items `a`, `b` and `c` comes back as `a` and `b`, and the parts of `c` are
/// gone with it.
#[cfg(test)]
pub fn with_last_items_removed(todo_list: &TodoList) -> Result<TodoList, RepoError> {
    let rows = to_rows(todo_list);
    let items = rows.items[..rows.items.len().saturating_sub(1)].to_vec();
    let estimates = rows
        .estimates
        .into_iter()
        .filter(|row| items.iter().any(|parent| parent.id == row.item_id))
        .collect::<Vec<_>>();
    let item_labels = rows
        .item_labels
        .into_iter()
        .filter(|row| items.iter().any(|parent| parent.id == row.item_id))
        .collect::<Vec<_>>();
    let steps = rows
        .steps
        .into_iter()
        .filter(|row| items.iter().any(|parent| parent.id == row.item_id))
        .collect::<Vec<_>>();
    from_rows(TodoListRows {
        todo_lists: rows.todo_lists,
        items,
        estimates,
        item_labels,
        steps,
    })
}

/// The same todo list under a fresh id: its parts' rows move with it, and a part with an id
/// of its own keeps that id. For the tests that one part cannot be in two todo lists.
#[cfg(test)]
pub fn copy_with_a_new_id(todo_list: &TodoList) -> Result<TodoList, RepoError> {
    let mut rows = to_rows(todo_list);
    let id = TodoListId::new();
    rows.todo_lists.id = id;
    for row in &mut rows.items {
        row.list_id = id;
    }
    from_rows(rows)
}

#[cfg(test)]
#[path = "todo_list_rows_test.rs"]
mod tests;
