//! The page of one task: its fields, the link that edits it, and the button that
//! deletes it.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::tasks::adapters::components::task_form::TaskFormOptions;
use crate::features::tasks::domain::task::Task;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/tasks/adapters/pages/task_show.html")]
pub struct TaskShowPage {
    pub layout: Layout,
    pub task: Task,
    /// The form's choices, which name the rows a reference points at.
    pub options: TaskFormOptions,
    /// Why the last try to delete it was refused, shown above the fields; none on a plain visit.
    pub problem: Option<&'static str>,
}
