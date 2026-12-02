//! The rows of one todo list: a struct per table, a field per column as the migration made
//! them, and the three functions that turn a `TodoList` into rows and back. `to_rows`, `from_rows`
//! and `full_sample` are written by hand or by a model; the guide beside the generator,
//! .sorcerer/spellbook/generators/persistence/guidance/mapping.md, says how.

use crate::features::accounts::domain::user::UserId;
use crate::features::todos::domain::todo_list::*;
use crate::shared::repo::RepoError;
use time::Date;

// The key of a row whose part has no id of its own: `to_rows` makes a fresh one for each such row
// on every save (`RowId::new()`), and the rows under it carry it as their parent. Stored as text,
// like every id.
crate::id_newtype!(RowId);

// The path of each id type a reference column keeps, from the root it refers to and the type's
// name: `id_type!(Tag: TagId)` is `crate::features::tags::domain::tag::TagId`.
macro_rules! id_type {
    (Tag: TagId) => {
        crate::features::tags::domain::tag::TagId
    };
    (Tag: TagId) => {
        crate::features::tags::domain::tag::TagId
    };
    (Tag: TagId) => {
        crate::features::tags::domain::tag::TagId
    };
}

/// A row of `todo_lists`: one TodoList.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct TodoListRow {
    pub id: TodoListId,
    pub owner_id: UserId,
    pub title: String,
    pub due_on: Option<Date>,
    pub tag_id: id_type!(Tag: TagId),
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
    pub blocker_waiting_on_tag_id: Option<id_type!(Tag: TagId)>,
}

/// A row of `estimates`: one Estimate, under its row of `items`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct EstimateRow {
    pub id: RowId,
    pub item_id: ItemId,
    pub amount: i64,
    pub unit: String,
    pub category_id: id_type!(Tag: TagId),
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
    let mut rows = TodoListRows {
        todo_lists: TodoListRow {
            id: todo_list.id,
            owner_id: todo_list.owner,
            title: todo_list.title.clone(),
            due_on: todo_list.due_on,
            tag_id: todo_list.tag,
        },
        items: Vec::new(),
        estimates: Vec::new(),
        item_labels: Vec::new(),
        steps: Vec::new(),
    };
    for (item_position, item) in todo_list.items.iter().enumerate() {
        rows.items.push(ItemRow {
            id: item.id,
            list_id: todo_list.id,
            position: position_of(item_position),
            text: item.text.clone(),
            done: item.done,
            blocker_kind: item.blocker.map(|blocker| blocker_kind(&blocker)),
            blocker_until_day: match item.blocker {
                Some(Blocker::Until { day }) => Some(day),
                _ => None,
            },
            blocker_waiting_on_tag_id: match item.blocker {
                Some(Blocker::WaitingOn { tag }) => Some(tag),
                _ => None,
            },
        });
        if let Some(estimate) = item.estimate {
            rows.estimates.push(EstimateRow {
                id: RowId::new(),
                item_id: item.id,
                amount: i64::from(estimate.amount),
                unit: unit_name(estimate.unit),
                category_id: estimate.category,
            });
        }
        for (label_position, label) in item.labels.iter().enumerate() {
            rows.item_labels.push(ItemLabelsRow {
                id: RowId::new(),
                item_id: item.id,
                position: position_of(label_position),
                value: label.clone(),
            });
        }
        for (step_position, step) in item.steps.iter().enumerate() {
            rows.steps.push(StepRow {
                id: RowId::new(),
                item_id: item.id,
                position: position_of(step_position),
                text: step.text.clone(),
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

/// The todo list the rows hold, built back with a struct literal. A stored value that does not
/// read as its field's type, a part whose parent row is missing, or a list whose positions are not
/// 0, 1, 2, … is `RepoError::Corrupt`, naming the table and the row.
pub fn from_rows(rows: TodoListRows) -> Result<TodoList, RepoError> {
    let TodoListRows {
        todo_lists: root,
        items,
        estimates,
        item_labels,
        steps,
    } = rows;
    if let Some(orphan) = items.iter().find(|item| item.list_id != root.id) {
        return Err(RepoError::Corrupt(format!(
            "items {}: list_id {} is no row of todo_lists",
            orphan.id, orphan.list_id
        )));
    }
    let item_ids: Vec<ItemId> = items.iter().map(|item| item.id).collect();
    let orphans = estimates
        .iter()
        .map(|row| ("estimates", row.id, row.item_id))
        .chain(
            item_labels
                .iter()
                .map(|row| ("item_labels", row.id, row.item_id)),
        )
        .chain(steps.iter().map(|row| ("steps", row.id, row.item_id)));
    for (table, id, item_id) in orphans {
        if !item_ids.contains(&item_id) {
            return Err(RepoError::Corrupt(format!(
                "{table} {id}: item_id {item_id} is no row of items"
            )));
        }
    }
    let items = in_order("items", root.id, items, |item| item.position)?
        .into_iter()
        .map(|item| item_of(item, &estimates, &item_labels, &steps))
        .collect::<Result<Vec<Item>, RepoError>>()?;
    return Ok(TodoList {
        id: root.id,
        owner: root.owner_id,
        title: root.title,
        due_on: root.due_on,
        tag: root.tag_id,
        items,
    });

    /// The item a row holds, with its estimate, blocker, labels and steps.
    fn item_of(
        row: ItemRow,
        estimates: &[EstimateRow],
        labels: &[ItemLabelsRow],
        steps: &[StepRow],
    ) -> Result<Item, RepoError> {
        let estimate = estimate_of(&row, estimates)?;
        let blocker = blocker_of(&row)?;
        let own_labels = labels
            .iter()
            .filter(|label| label.item_id == row.id)
            .cloned()
            .collect();
        let labels = in_order("item_labels", row.id, own_labels, |label| label.position)?
            .into_iter()
            .map(|label| label.value)
            .collect();
        let own_steps = steps
            .iter()
            .filter(|step| step.item_id == row.id)
            .cloned()
            .collect();
        let steps = in_order("steps", row.id, own_steps, |step| step.position)?
            .into_iter()
            .map(|step| Step { text: step.text })
            .collect();
        Ok(Item {
            id: row.id,
            text: row.text,
            done: row.done,
            estimate,
            blocker,
            labels,
            steps,
        })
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

    /// An item's estimate: its one row in `estimates`, none when it has no row there.
    fn estimate_of(
        item: &ItemRow,
        estimates: &[EstimateRow],
    ) -> Result<Option<Estimate>, RepoError> {
        let mut own = estimates.iter().filter(|row| row.item_id == item.id);
        let (Some(row), None) = (own.next(), own.next()) else {
            return match estimates.iter().any(|row| row.item_id == item.id) {
                true => Err(RepoError::Corrupt(format!(
                    "estimates of {}: more than one row",
                    item.id
                ))),
                false => Ok(None),
            };
        };
        let amount = u32::try_from(row.amount).map_err(|_| {
            RepoError::Corrupt(format!("estimates.amount: {} is not a u32", row.amount))
        })?;
        Ok(Some(Estimate {
            amount,
            unit: time_unit(&row.unit)?,
            category: row.category_id,
        }))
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
                "estimates.unit: {other} is not a TimeUnit"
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
    let painting = Item {
        id: ItemId::new(),
        text: "Paint the fence".to_owned(),
        done: false,
        estimate: Some(Estimate {
            amount: 90,
            unit: TimeUnit::Minutes,
            category: estimate_category,
        }),
        blocker: Some(Blocker::WaitingOn {
            tag: blocker_waiting_on_tag,
        }),
        labels: vec!["outside".to_owned(), "weekend".to_owned()],
        steps: vec![
            Step {
                text: "Choose a colour".to_owned(),
            },
            Step {
                text: "Sand the old paint off".to_owned(),
            },
        ],
    };
    let shopping = Item {
        id: ItemId::new(),
        text: "Buy brushes".to_owned(),
        done: true,
        estimate: Some(Estimate {
            amount: 2,
            unit: TimeUnit::Hours,
            category: estimate_category,
        }),
        blocker: Some(Blocker::Until {
            day: time::macros::date!(2026 - 12 - 04),
        }),
        labels: vec!["errand".to_owned()],
        steps: Vec::new(),
    };
    let cleaning = Item {
        id: ItemId::new(),
        text: "Clean the brushes".to_owned(),
        done: false,
        estimate: None,
        blocker: None,
        labels: Vec::new(),
        steps: vec![Step {
            text: "Rinse them in warm water".to_owned(),
        }],
    };
    TodoList {
        id: TodoListId::new(),
        owner,
        title: "Weekend jobs".to_owned(),
        due_on: Some(time::macros::date!(2026 - 12 - 05)),
        tag: todo_list_tag,
        items: vec![painting, shopping, cleaning],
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
