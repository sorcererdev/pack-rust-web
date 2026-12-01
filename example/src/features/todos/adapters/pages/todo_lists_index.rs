//! The list of the person's todo lists, each linking to its page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::todos::domain::todo_list::TodoList;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/todos/adapters/pages/todo_lists_index.html")]
pub struct TodoListsIndexPage {
    pub layout: Layout,
    /// Newest first.
    pub rows: Vec<TodoList>,
}
