//! The page of one project: its fields, the link that edits it, and the button that
//! deletes it.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::project_form::ProjectFormOptions;
use crate::features::projects::domain::project::Project;
use crate::features::tasks::adapters::components::task_form::TaskForm;
use crate::features::tasks::adapters::components::task_form::TaskFormOptions;
use crate::features::tasks::adapters::components::task_form::TaskFormView;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/pages/project_show.html")]
pub struct ProjectShowPage {
    pub layout: Layout,
    pub project: Project,
    /// The form's choices, which name the rows a reference points at.
    pub options: ProjectFormOptions,
    /// Why the last try to delete it was refused, shown above the fields; none on a plain visit.
    pub problem: Option<&'static str>,
    pub task_form: TaskFormView,
}

/// The form that adds tasks on this page, posting to `/tasks`: its
/// project is `project`, filled in already, and after each add the person
/// comes back to `here`, this page's own path. It has no Cancel link.
///
/// Example: on the page at `/projects/7`, `task_form(options, id, "/projects/7")`.
pub fn task_form(
    options: TaskFormOptions,
    project: impl std::fmt::Display,
    here: &str,
) -> TaskFormView {
    let form = TaskForm {
        project_id: project.to_string(),
        ..TaskForm::default()
    };
    TaskFormView::to_add("/tasks", "", options)
        .prefilled(form)
        .returning_to(here)
}

#[cfg(test)]
#[path = "project_show_test.rs"]
mod tests;
