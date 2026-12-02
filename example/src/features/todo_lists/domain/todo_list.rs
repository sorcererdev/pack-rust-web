//! Todo list: the root of one aggregate, written to be finished by hand.
//!
//! Its owned parts (a `Vec<Item>` field and the `Item` type) and its references to other roots
//! (a `tag: TagId` field) are written here by hand. Run `spellbook model TodoList` to see what
//! spellbook reads from this file.

crate::id_newtype!(TodoListId);

/// The fields whose value no two `TodoList`s may share (no two of one person's, when it has
/// an owner), each given to the starter as `name:text:unique`. Nothing keeps this by itself:
/// once `spellbook new persistence` has made the root's table, add a unique index for each field
/// here with `spellbook new migration` (on the owner column and the field, or the field alone
/// when there is no owner).
pub const UNIQUE: &[&str] = &["title"];

/// One todo list. Its fields are public: the code that reads it reads them directly, and
/// the methods that change it go in the empty `impl` below.
#[derive(Debug, Clone, PartialEq)]
pub struct TodoList {
    pub id: TodoListId,
    pub title: String,
    pub owner: crate::features::accounts::domain::user::UserId,
    pub due_on: Option<time::Date>,
}

impl TodoList {
    /// A new todo list with an id of its own.
    pub fn new(
        title: String,
        owner: crate::features::accounts::domain::user::UserId,
        due_on: Option<time::Date>,
    ) -> TodoList {
        TodoList {
            id: TodoListId::new(),
            title,
            owner,
            due_on,
        }
    }

    /// Changes the values a person may edit: every field but the owner. This is the method the
    /// edit page and `update_todo_list` call, and it is yours from now on: add the rule
    /// checks here (make it return a `Result` and refuse what the todo list may not hold),
    /// since nothing else stands between a person's input and the stored todo list.
    pub fn edit(&mut self, title: String, due_on: Option<time::Date>) {
        self.title = title;
        self.due_on = due_on;
    }
}

// The other methods that change the todo list go here, one per thing a person can do to it.
impl TodoList {}

/// The sample todo list, one every rule accepts: the one the tests start from. Each
/// field takes its kind's sample, and an optional field is left empty.
#[cfg(test)]
pub fn sample() -> TodoList {
    TodoList::new(
        crate::shared::test::sample_text(),
        crate::features::accounts::domain::user::UserId::new(),
        None,
    )
}

#[cfg(test)]
#[path = "todo_list_test.rs"]
mod tests;
