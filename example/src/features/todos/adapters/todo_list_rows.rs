//! The rows of one todo list: a struct per table, a field per column as the migration made
//! them, and the three functions that turn a `TodoList` into rows and back. `to_rows`, `from_rows`
//! and `full_sample` are written by hand or by a model; the guide beside the generator,
//! .sorcerer/spellbook/generators/persistence/guidance/mapping.md, says how.

use crate::features::todos::domain::todo_list::*;
use crate::shared::repo::RepoError;

// The key of a row whose part has no id of its own: `to_rows` makes a fresh one for each such row
// on every save (`RowId::new()`), and the rows under it carry it as their parent. Stored as text,
// like every id.
crate::id_newtype!(RowId);

// The path of each id type a reference column keeps, from the type's name: `id_type!(TagId)` is
// `crate::features::tags::domain::tag::TagId`.
macro_rules! id_type {
    (TagId) => {
        crate::features::tags::domain::tag::TagId
    };
    (TagId) => {
        crate::features::tags::domain::tag::TagId
    };
    (TagId) => {
        crate::features::tags::domain::tag::TagId
    };
}

/// A row of `todo_lists`: one TodoList.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct TodoListRow {
    pub id: TodoListId,
    pub owner_id: crate::features::accounts::domain::user::UserId,
    pub title: String,
    pub due_on: Option<time::Date>,
    pub tag_id: id_type!(TagId),
}

/// A row of `items`: one Item, under its row of `todo_lists`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct ItemRow {
    pub id: ItemId,
    pub list_id: TodoListId,
    pub position: i64,
    pub text: String,
    pub done: bool,
    pub estimate_amount: Option<i64>,
    pub estimate_unit: Option<String>,
    pub estimate_category_id: Option<id_type!(TagId)>,
    pub blocker_kind: Option<String>,
    pub blocker_until_day: Option<time::Date>,
    pub blocker_waiting_on_tag_id: Option<id_type!(TagId)>,
}

/// A row of `steps`: one Step, under its row of `items`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct StepRow {
    pub id: RowId,
    pub item_id: ItemId,
    pub position: i64,
    pub text: String,
}

/// Every row of one todo list, a field per table, parents first: the root's row, then each
/// part's rows in the order `to_rows` walks them.
#[derive(Debug, Clone, PartialEq)]
pub struct TodoListRows {
    pub todo_lists: TodoListRow,
    pub items: Vec<ItemRow>,
    pub steps: Vec<StepRow>,
}

/// The rows of one todo list: its root's row, then every part's row, parents first and each
/// list in its order. A part's row carries its parent's key and, in a list, its place from 0
/// (`position_of`).
pub fn to_rows(todo_list: &TodoList) -> TodoListRows {
    let mut rows = TodoListRows {
        todo_lists: TodoListRow {
            id: todo_list.id(),
            owner_id: todo_list.owner(),
            title: todo_list.title().to_owned(),
            due_on: todo_list.due_on(),
            tag_id: todo_list.tag(),
        },
        items: Vec::new(),
        steps: Vec::new(),
    };
    for (item_position, item) in todo_list.items().iter().enumerate() {
        rows.items.push(ItemRow {
            id: item.id(),
            list_id: todo_list.id(),
            position: position_of(item_position),
            text: item.text().to_owned(),
            done: item.done(),
            estimate_amount: item.estimate().map(|estimate| i64::from(estimate.amount())),
            estimate_unit: item.estimate().map(|estimate| unit_name(estimate.unit())),
            estimate_category_id: item.estimate().map(|estimate| estimate.category()),
            blocker_kind: item.blocker().map(|blocker| blocker_kind(&blocker)),
            blocker_until_day: match item.blocker() {
                Some(Blocker::Until { day }) => Some(day),
                _ => None,
            },
            blocker_waiting_on_tag_id: match item.blocker() {
                Some(Blocker::WaitingOn { tag }) => Some(tag),
                _ => None,
            },
        });
        for (step_position, step) in item.steps().iter().enumerate() {
            rows.steps.push(StepRow {
                id: RowId::new(),
                item_id: item.id(),
                position: position_of(step_position),
                text: step.text().to_owned(),
            });
        }
    }
    return rows;

    /// Which variant a blocker is, as its column keeps it: the variant's name.
    fn blocker_kind(blocker: &Blocker) -> String {
        match blocker {
            Blocker::Until { .. } => "Until".to_owned(),
            Blocker::WaitingOn { .. } => "WaitingOn".to_owned(),
        }
    }

    /// A time unit as its column keeps it: the variant's name.
    fn unit_name(unit: TimeUnit) -> String {
        match unit {
            TimeUnit::Minutes => "Minutes".to_owned(),
            TimeUnit::Hours => "Hours".to_owned(),
        }
    }
}

/// The todo list the rows hold, built back with `from_parts`. A stored value that does not
/// read as its field's type, a part whose parent row is missing, or a list whose positions are not
/// 0, 1, 2, … is `RepoError::Corrupt`, naming the table and the row.
pub fn from_rows(rows: TodoListRows) -> Result<TodoList, RepoError> {
    let TodoListRows {
        todo_lists: root,
        items,
        steps,
    } = rows;
    if let Some(orphan) = items.iter().find(|item| item.list_id != root.id) {
        return Err(RepoError::Corrupt(format!(
            "items {}: list_id {} is no row of todo_lists",
            orphan.id, orphan.list_id
        )));
    }
    if let Some(orphan) = steps
        .iter()
        .find(|step| !items.iter().any(|item| item.id == step.item_id))
    {
        return Err(RepoError::Corrupt(format!(
            "steps {}: item_id {} is no row of items",
            orphan.id, orphan.item_id
        )));
    }
    let items = in_order("items", root.id, items, |item| item.position)?
        .into_iter()
        .map(|item| item_of(item, &steps))
        .collect::<Result<Vec<Item>, RepoError>>()?;
    return Ok(TodoList::from_parts(
        root.id,
        root.owner_id,
        root.title,
        root.due_on,
        root.tag_id,
        items,
    ));

    /// The item a row holds, with its steps in order.
    fn item_of(row: ItemRow, steps: &[StepRow]) -> Result<Item, RepoError> {
        let own_steps = steps
            .iter()
            .filter(|step| step.item_id == row.id)
            .cloned()
            .collect();
        let steps = in_order("steps", row.id, own_steps, |step| step.position)?
            .into_iter()
            .map(|step| Step::from_parts(step.text))
            .collect();
        let estimate = estimate_of(&row)?;
        let blocker = blocker_of(&row)?;
        Ok(Item::from_parts(
            row.id, row.text, row.done, estimate, blocker, steps,
        ))
    }

    /// One parent's rows sorted by position, when the positions are 0, 1, 2, …
    fn in_order<R>(
        table: &str,
        parent: impl std::fmt::Display,
        mut rows: Vec<R>,
        position: impl Fn(&R) -> i64,
    ) -> Result<Vec<R>, RepoError> {
        rows.sort_by_key(&position);
        let first_wrong =
            (0..rows.len()).find(|index| position(&rows[*index]) != position_of(*index));
        match first_wrong {
            Some(index) => Err(RepoError::Corrupt(format!(
                "{table} of {parent}: position {index} is missing or repeated"
            ))),
            None => Ok(rows),
        }
    }

    /// An item's estimate: none when both its columns are empty.
    fn estimate_of(row: &ItemRow) -> Result<Option<Estimate>, RepoError> {
        match (
            row.estimate_amount,
            row.estimate_unit.as_deref(),
            row.estimate_category_id,
        ) {
            (None, None, None) => Ok(None),
            (Some(amount), Some(unit), Some(category)) => {
                let amount = u32::try_from(amount).map_err(|_| {
                    RepoError::Corrupt(format!("items.estimate_amount: {amount} is not a u32"))
                })?;
                Ok(Some(Estimate::from_parts(
                    amount,
                    time_unit(unit)?,
                    category,
                )))
            }
            _ => Err(RepoError::Corrupt(format!(
                "items {}: estimate_amount, estimate_unit and estimate_category_id are not all set or all empty",
                row.id
            ))),
        }
    }

    /// An item's blocker: none when its kind is empty, else the variant its kind names, whose
    /// column must be set.
    fn blocker_of(row: &ItemRow) -> Result<Option<Blocker>, RepoError> {
        let missing = |column: &str| {
            RepoError::Corrupt(format!(
                "items {}: {column} is empty for its blocker",
                row.id
            ))
        };
        match row.blocker_kind.as_deref() {
            None => Ok(None),
            Some("Until") => {
                let day = row
                    .blocker_until_day
                    .ok_or_else(|| missing("blocker_until_day"))?;
                Ok(Some(Blocker::Until { day }))
            }
            Some("WaitingOn") => {
                let tag = row
                    .blocker_waiting_on_tag_id
                    .ok_or_else(|| missing("blocker_waiting_on_tag_id"))?;
                Ok(Some(Blocker::WaitingOn { tag }))
            }
            Some(other) => Err(RepoError::Corrupt(format!(
                "items.blocker_kind: {other} is not a Blocker"
            ))),
        }
    }

    /// The time unit a column names.
    fn time_unit(name: &str) -> Result<TimeUnit, RepoError> {
        match name {
            "Minutes" => Ok(TimeUnit::Minutes),
            "Hours" => Ok(TimeUnit::Hours),
            other => Err(RepoError::Corrupt(format!(
                "items.estimate_unit: {other} is not a TimeUnit"
            ))),
        }
    }
}

/// A list index as the position column keeps it, for `to_rows` and for the order `from_rows`
/// checks. No list holds more than `i64::MAX` items, so the fallback is never taken.
///
/// Example: the third item of a list, index 2, has position `2`.
pub fn position_of(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}

/// One todo list that uses every part of the model, for the tests: two items or more in each
/// list, parts at every level, each optional value set in one place and empty in another.
/// It belongs to `owner`; each reference is an id the caller has stored.
#[cfg(test)]
pub fn full_sample(
    owner: crate::features::accounts::domain::user::UserId,
    todo_list_tag: crate::features::tags::domain::tag::TagId,
    estimate_category: crate::features::tags::domain::tag::TagId,
    blocker_waiting_on_tag: crate::features::tags::domain::tag::TagId,
) -> TodoList {
    let painting = Item::from_parts(
        ItemId::new(),
        "Paint the fence".to_owned(),
        false,
        Some(Estimate::from_parts(
            90,
            TimeUnit::Minutes,
            estimate_category,
        )),
        Some(Blocker::WaitingOn {
            tag: blocker_waiting_on_tag,
        }),
        vec![
            Step::from_parts("Choose a colour".to_owned()),
            Step::from_parts("Sand the old paint off".to_owned()),
        ],
    );
    let shopping = Item::from_parts(
        ItemId::new(),
        "Buy brushes".to_owned(),
        true,
        Some(Estimate::from_parts(2, TimeUnit::Hours, estimate_category)),
        Some(Blocker::Until {
            day: time::macros::date!(2026 - 12 - 04),
        }),
        Vec::new(),
    );
    let cleaning = Item::from_parts(
        ItemId::new(),
        "Clean the brushes".to_owned(),
        false,
        None,
        None,
        vec![Step::from_parts("Rinse them in warm water".to_owned())],
    );
    TodoList::from_parts(
        TodoListId::new(),
        owner,
        "Weekend jobs".to_owned(),
        Some(time::macros::date!(2026 - 12 - 05)),
        todo_list_tag,
        vec![painting, shopping, cleaning],
    )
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
    let steps = rows
        .steps
        .into_iter()
        .filter(|row| items.iter().any(|parent| parent.id == row.item_id))
        .collect::<Vec<_>>();
    from_rows(TodoListRows {
        todo_lists: rows.todo_lists,
        items,
        steps,
    })
}

#[cfg(test)]
#[path = "todo_list_rows_test.rs"]
mod tests;
