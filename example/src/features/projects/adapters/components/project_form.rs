//! The project form: what the browser sends, read into a `ProjectInput` with a
//! message for every field that does not read, and the form drawn as a table row.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::features::projects::domain::project::Project;
use crate::features::projects::domain::project::ProjectId;
use crate::features::projects::domain::project::ProjectInput;
use crate::shared::form::{self, FieldErrors};
use crate::shared::htmx;

/// The form as the browser sends it: every field as text. An unticked checkbox sends nothing,
/// so a field that is not sent is empty. `return_to` is not a field of the model: a form hosted
/// on another page carries that page's path there, to go back to after an add.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ProjectForm {
    pub return_to: String,
    pub name: String,
    pub notes: String,
}

impl TryFrom<ProjectForm> for ProjectInput {
    type Error = FieldErrors;

    /// Every field read; when any does not read, the message of each one that does not.
    fn try_from(form: ProjectForm) -> Result<ProjectInput, FieldErrors> {
        let errors = problems(&form);
        match parsed(&form) {
            Some(input) if errors.is_empty() => Ok(input),
            _ => Err(errors),
        }
    }
}

impl From<&Project> for ProjectForm {
    /// The form filled in with a stored project: where editing it starts.
    fn from(project: &Project) -> ProjectForm {
        ProjectForm {
            name: String::clone(&project.name),
            notes: form::shown_optional(&project.notes, String::clone),
            // shown
            return_to: String::new(),
        }
    }
}

impl ProjectForm {
    /// A blank form that keeps only this one's references and `return_to`: what a form hosted on
    /// another page starts from after an add, so the next project goes to the same rows.
    pub fn with_references_only(&self) -> ProjectForm {
        ProjectForm {
            return_to: self.return_to.clone(),
            ..ProjectForm::default()
        }
    }

    /// The form as the browser would send it, field name and text: what a route test posts.
    #[cfg(test)]
    pub fn pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("name", self.name.clone()),
            ("notes", self.notes.clone()),
            // pairs
        ]
    }
}

/// Each field that does not read, with its message.
fn problems(form: &ProjectForm) -> FieldErrors {
    FieldErrors::from_problems([
        ("name", form::text(&form.name).err()),
        ("notes", form::optional(&form.notes, form::text).err()),
        // problems
    ])
}

/// The input, when every field reads.
fn parsed(form: &ProjectForm) -> Option<ProjectInput> {
    Some(ProjectInput {
        name: form::text(&form.name).ok()?,
        notes: form::optional(&form.notes, form::text).ok()?,
        // parsed
    })
}

/// The choices the form's `<select>`s offer: the person's own rows, one list per reference.
#[derive(Debug, Clone, Default)]
pub struct ProjectFormOptions {}

/// The form as a table row: blank to add a new project, filled in to edit one, with each
/// field's messages after a try that did not read.
#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/components/project_form.html")]
pub struct ProjectFormRow {
    pub form: ProjectForm,
    pub errors: FieldErrors,
    /// Where it sends: the list's address to add, the row's address to edit.
    pub action: String,
    /// `post` to add, `put` to edit.
    pub method: &'static str,
    pub options: ProjectFormOptions,
    /// The row's element id: `project-new`, or the edited row's own, so the swap keeps it.
    pub row_id: String,
    /// The id of the row's `<form>`, which each of its inputs names.
    pub form_id: String,
}

impl ProjectFormRow {
    /// The blank form that adds a new project, sent to `action`, the list's address.
    pub fn to_add(action: &str, options: ProjectFormOptions) -> ProjectFormRow {
        ProjectFormRow::drawn(
            ProjectForm::default(),
            action,
            "post",
            options,
            "project-new".to_string(),
        )
    }

    /// The form that edits the project `id`, filled in with `form`, sent to `action`, the
    /// row's address.
    pub fn to_edit(
        id: ProjectId,
        form: ProjectForm,
        action: &str,
        options: ProjectFormOptions,
    ) -> ProjectFormRow {
        ProjectFormRow::drawn(form, action, "put", options, format!("project-{id}"))
    }

    /// This form with `form`'s values: a page that hosts the add form fills in what it already
    /// knows, such as the row the new project belongs to.
    ///
    /// Example: `to_add(action, options).prefilled(form)`, with `form` the default but one
    /// reference set.
    pub fn prefilled(self, form: ProjectForm) -> ProjectFormRow {
        ProjectFormRow { form, ..self }
    }

    /// This form sending the person back to `path` after an add (a hidden `return_to`), rather
    /// than to the list: the page that hosts it.
    ///
    /// Example: `to_add("/tasks", options).returning_to("/projects/7")` adds a task, then shows
    /// `/projects/7` again.
    pub fn returning_to(self, path: &str) -> ProjectFormRow {
        let form = ProjectForm {
            return_to: path.to_string(),
            ..self.form
        };
        ProjectFormRow { form, ..self }
    }

    /// The blank form to show after `sent` was added. When `sent` came from a page on this site
    /// (its `return_to` passes `htmx::local_path`), it keeps `sent`'s references and goes back
    /// to that page again; otherwise it stays blank.
    ///
    /// Example: a task added from `/projects/7` gives a form with the same project,
    /// returning to `/projects/7`; one whose `return_to` is `//evil.example` gives a blank form.
    pub fn after_adding(self, sent: &ProjectForm) -> ProjectFormRow {
        match htmx::local_path(&sent.return_to) {
            Some(path) => self
                .prefilled(sent.with_references_only())
                .returning_to(path),
            None => self,
        }
    }

    fn drawn(
        form: ProjectForm,
        action: &str,
        method: &'static str,
        options: ProjectFormOptions,
        row_id: String,
    ) -> ProjectFormRow {
        ProjectFormRow {
            form,
            errors: FieldErrors::default(),
            action: action.to_string(),
            method,
            options,
            form_id: format!("{row_id}-form"),
            row_id,
        }
    }
}

#[cfg(test)]
#[path = "project_form_test.rs"]
mod tests;
