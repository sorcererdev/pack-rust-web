//! The Project page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::domain::project::Project;
use crate::features::tasks::adapters::components::task_form::TaskForm;
use crate::features::tasks::adapters::components::task_form::TaskFormOptions;
use crate::features::tasks::adapters::components::task_form::TaskFormRow;
use crate::shared::layout::Layout;

/// One project: its name and notes, and the form that adds a task to it.
#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/pages/project_show.html")]
pub struct ProjectShowPage {
    pub layout: Layout,
    pub project: Project,
    pub task_form: TaskFormRow,
}

/// The form that adds tasks on this page, posting to `/tasks`: its
/// project is `project`, filled in already, and after each add the person
/// comes back to `here`, this page's own path.
///
/// Example: on the page at `/projects/7`, `task_form_row(options, id, "/projects/7")`.
pub fn task_form_row(
    options: TaskFormOptions,
    project: impl std::fmt::Display,
    here: &str,
) -> TaskFormRow {
    let form = TaskForm {
        project_id: project.to_string(),
        ..TaskForm::default()
    };
    TaskFormRow::to_add("/tasks", options)
        .prefilled(form)
        .returning_to(here)
}

#[cfg(test)]
#[path = "project_show_test.rs"]
mod tests;
