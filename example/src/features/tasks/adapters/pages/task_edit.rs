//! The page that edits a task: its form filled in, or the form a person sent with
//! its problems beside the fields.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::tasks::adapters::components::task_form::TaskFormView;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/tasks/adapters/pages/task_edit.html")]
pub struct TaskEditPage {
    pub layout: Layout,
    pub form: TaskFormView,
}
