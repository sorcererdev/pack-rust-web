//! TodoList: a person's list of things to do, with the items on it.

use crate::features::accounts::domain::user::UserId;
use crate::features::tags::domain::tag::TagId;

crate::id_newtype!(TodoListId);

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

/// One thing to do on a list.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    text: String,
    done: bool,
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
        self.items.push(Item { text, done: false });
        Ok(())
    }

    /// Ticks an item off.
    pub fn tick(&mut self, position: usize) -> Result<(), TodoListError> {
        let found = self.items.get_mut(position);
        found.map(|item| item.done = true).ok_or(TodoListError::NoSuchItem)
    }

    /// How many items are not ticked yet.
    pub fn left(&self) -> usize {
        self.items.iter().filter(|item| !item.done).count()
    }
}

impl Item {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn done(&self) -> bool {
        self.done
    }

    pub(crate) fn from_parts(text: String, done: bool) -> Item {
        Item { text, done }
    }
}

#[derive(Debug, PartialEq)]
pub enum TodoListError {
    EmptyItem,
    NoSuchItem,
}
