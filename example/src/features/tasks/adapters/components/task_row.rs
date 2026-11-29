//! The task row component: one task as a table row, an htmx fragment,
//! never a whole page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::tasks::adapters::components::task_form::TaskFormOptions;
use crate::features::tasks::domain::task::Task;

/// The field is named like the index page's loop variable, so the page includes the same
/// template once per row.
#[derive(Template, WebTemplate)]
#[template(path = "features/tasks/adapters/components/task_row.html")]
pub struct TaskRow {
    pub task: Task,
    /// The form's choices, which name the rows its references point at.
    pub options: TaskFormOptions,
}
