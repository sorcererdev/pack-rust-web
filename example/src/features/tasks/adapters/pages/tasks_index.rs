//! The tasks page: the person's tasks, a page at a time, under the form
//! that adds one.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::tasks::adapters::components::task_form::TaskForm;
use crate::features::tasks::adapters::components::task_form::TaskFormOptions;
use crate::features::tasks::adapters::components::task_form::TaskFormRow;
use crate::features::tasks::domain::task::Task;
use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;
use crate::shared::paging::Listing;

/// The page's fields after `listing` are the add form's, by the names its template uses: the
/// page includes that template (and the row's, once per row) rather than rendering it apart.
#[derive(Template, WebTemplate)]
#[template(path = "features/tasks/adapters/pages/tasks_index.html")]
pub struct TasksIndexPage {
    pub layout: Layout,
    pub listing: Listing<Task>,
    pub form: TaskForm,
    pub errors: FieldErrors,
    pub action: String,
    pub method: &'static str,
    pub options: TaskFormOptions,
    pub row_id: String,
    pub form_id: String,
}

impl TasksIndexPage {
    /// The page for `listing`, with `new_row` as its add form.
    pub fn new(layout: Layout, listing: Listing<Task>, new_row: TaskFormRow) -> TasksIndexPage {
        let TaskFormRow {
            form,
            errors,
            action,
            method,
            options,
            row_id,
            form_id,
        } = new_row;
        TasksIndexPage {
            layout,
            listing,
            form,
            errors,
            action,
            method,
            options,
            row_id,
            form_id,
        }
    }
}
