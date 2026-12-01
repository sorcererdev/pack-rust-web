//! The page that makes a new todo list: a plain form posted to `/todo_lists`.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::todos::adapters::pages::todo_list_show::{TodoListOptions, TodoListProblem};
use crate::features::todos::adapters::todo_list_routes::CreateTodoListForm;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/todos/adapters/pages/todo_list_new.html")]
pub struct TodoListNewPage {
    pub layout: Layout,
    /// What was typed: blank at first, kept when the form comes back with its messages.
    pub form: CreateTodoListForm,
    pub problem: TodoListProblem,
    pub options: TodoListOptions,
}
