//! TodoList: a person's list of things to do, with the items on it.

use crate::features::accounts::domain::user::UserId;
use crate::features::tags::domain::tag::TagId;
use time::Date;

crate::id_newtype!(TodoListId);
crate::id_newtype!(ItemId);

/// A person's list of things to do. It owns its items and points at a tag by id.
#[derive(Debug, Clone, PartialEq)]
pub struct TodoList {
    pub id: TodoListId,
    pub owner: UserId,
    pub title: String,
    pub due_on: Option<time::Date>,
    pub tag: TagId,
    pub items: Vec<Item>,
}

/// One thing to do on a list, with an id of its own so a person can tick it off by id. It may
/// have an estimate, a blocker, labels (plain text) and steps, which have no id of their own.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: ItemId,
    pub text: String,
    pub done: bool,
    pub estimate: Option<Estimate>,
    pub blocker: Option<Blocker>,
    pub labels: Vec<String>,
    pub steps: Vec<Step>,
}

/// How long an item should take, and the kind of work it was measured against (a tag): a value,
/// with no id, kept inside its item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate {
    pub amount: u32,
    pub unit: TimeUnit,
    pub category: TagId,
}

/// What an estimate counts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimeUnit {
    Minutes,
    Hours,
}

/// What an item waits for, if anything: a day, or the work of a tag. An enum whose variants hold
/// data, kept in its item's row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Blocker {
    Until { day: Date },
    WaitingOn { tag: TagId },
}

/// One step of an item, in order. It has no id: it is known by its place in the item.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub text: String,
}

impl TodoList {
    /// A new, empty list with an id of its own.
    pub fn new(owner: UserId, title: String, due_on: Option<time::Date>, tag: TagId) -> TodoList {
        TodoList {
            id: TodoListId::new(),
            owner,
            title,
            due_on,
            tag,
            items: Vec::new(),
        }
    }

    /// Puts an item on the list.
    pub fn add_item(&mut self, text: String) -> Result<(), TodoListError> {
        if text.trim().is_empty() {
            return Err(TodoListError::EmptyItem);
        }
        self.items.push(Item {
            id: ItemId::new(),
            text,
            done: false,
            estimate: None,
            blocker: None,
            labels: Vec::new(),
            steps: Vec::new(),
        });
        Ok(())
    }

    /// Ticks an item off.
    pub fn tick(&mut self, item: ItemId) -> Result<(), TodoListError> {
        let found = self.items.iter_mut().find(|found| found.id == item);
        found
            .map(|item| item.done = true)
            .ok_or(TodoListError::NoSuchItem)
    }

    /// How many items are not ticked yet.
    pub fn left(&self) -> usize {
        self.items.iter().filter(|item| !item.done).count()
    }
}

impl Item {}

impl Estimate {}

impl Step {}

#[derive(Debug, PartialEq)]
pub enum TodoListError {
    EmptyItem,
    NoSuchItem,
}

#[cfg(test)]
#[path = "todo_list_test.rs"]
mod tests;
