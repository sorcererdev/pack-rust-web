//! The tasks page: the person's tasks, a page at a time, each row
//! linking to its own page, and a link to the page that adds one.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::tasks::adapters::components::task_form::TaskFormOptions;
use crate::features::tasks::domain::task::Task;
use crate::shared::layout::Layout;
use crate::shared::paging::Listing;

#[derive(Template, WebTemplate)]
#[template(path = "features/tasks/adapters/pages/tasks_index.html")]
pub struct TasksIndexPage {
    pub layout: Layout,
    pub listing: Listing<Task>,
    /// The form's choices, which name the rows a reference points at.
    pub options: TaskFormOptions,
}
