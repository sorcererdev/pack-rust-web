//! TodoList: a person's list of things to do, with the items on it.

use crate::features::accounts::domain::user::UserId;
use crate::features::tags::domain::tag::TagId;

crate::id_newtype!(TodoListId);
crate::id_newtype!(ItemId);

/// A person's list of things to do. It owns its items and points at a tag by id.
#[derive(Debug, Clone, PartialEq)]
pub struct TodoList {
    id: TodoListId,
    owner: UserId,
    title: String,
    due_on: Option<time::Date>,
    tag: TagId,
    items: Vec<Item>,
}

/// One thing to do on a list, with an id of its own so a person can tick it off by id. It may
/// have an estimate, a blocker, labels (plain text) and steps, which have no id of their own.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    id: ItemId,
    text: String,
    done: bool,
    estimate: Option<Estimate>,
    blocker: Option<Blocker>,
    labels: Vec<String>,
    steps: Vec<Step>,
}

/// How long an item should take, and the kind of work it was measured against (a tag): a value,
/// with no id, kept inside its item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate {
    amount: u32,
    unit: TimeUnit,
    category: TagId,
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
    Until { day: time::Date },
    WaitingOn { tag: TagId },
}

/// One step of an item, in order. It has no id: it is known by its place in the item.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    text: String,
}

impl TodoList {
    pub fn id(&self) -> TodoListId {
        self.id
    }

    pub fn owner(&self) -> UserId {
        self.owner
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn due_on(&self) -> Option<time::Date> {
        self.due_on
    }

    pub fn tag(&self) -> TagId {
        self.tag
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// A new, empty list with an id of its own.
    pub fn new(owner: UserId, title: String, due_on: Option<time::Date>, tag: TagId) -> TodoList {
        TodoList::from_parts(TodoListId::new(), owner, title, due_on, tag, Vec::new())
    }

    pub(crate) fn from_parts(
        id: TodoListId,
        owner: UserId,
        title: String,
        due_on: Option<time::Date>,
        tag: TagId,
        items: Vec<Item>,
    ) -> TodoList {
        TodoList {
            id,
            owner,
            title,
            due_on,
            tag,
            items,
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

impl Item {
    pub fn id(&self) -> ItemId {
        self.id
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn done(&self) -> bool {
        self.done
    }

    pub fn estimate(&self) -> Option<Estimate> {
        self.estimate
    }

    pub fn blocker(&self) -> Option<Blocker> {
        self.blocker
    }

    pub fn labels(&self) -> &[String] {
        &self.labels
    }

    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    pub(crate) fn from_parts(
        id: ItemId,
        text: String,
        done: bool,
        estimate: Option<Estimate>,
        blocker: Option<Blocker>,
        labels: Vec<String>,
        steps: Vec<Step>,
    ) -> Item {
        Item {
            id,
            text,
            done,
            estimate,
            blocker,
            labels,
            steps,
        }
    }
}

impl Estimate {
    pub fn amount(&self) -> u32 {
        self.amount
    }

    pub fn unit(&self) -> TimeUnit {
        self.unit
    }

    pub fn category(&self) -> TagId {
        self.category
    }

    pub(crate) fn from_parts(amount: u32, unit: TimeUnit, category: TagId) -> Estimate {
        Estimate {
            amount,
            unit,
            category,
        }
    }
}

impl Step {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn from_parts(text: String) -> Step {
        Step { text }
    }
}

#[derive(Debug, PartialEq)]
pub enum TodoListError {
    EmptyItem,
    NoSuchItem,
}

#[cfg(test)]
#[path = "todo_list_test.rs"]
mod tests;
