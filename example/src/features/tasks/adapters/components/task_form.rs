//! The task form: what the browser sends, read into a `TaskInput` with a
//! message for every field that does not read, and the form drawn as a table row.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::features::projects::domain::project::ProjectId;
use crate::features::tasks::domain::task::Task;
use crate::features::tasks::domain::task::TaskId;
use crate::features::tasks::domain::task::TaskInput;
use crate::shared::form::{self, FieldErrors};
use crate::shared::htmx;

/// The form as the browser sends it: every field as text. An unticked checkbox sends nothing,
/// so a field that is not sent is empty. `return_to` is not a field of the model: a form hosted
/// on another page carries that page's path there, to go back to after an add.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TaskForm {
    pub return_to: String,
    pub project_id: String,
    pub title: String,
    pub due_on: String,
    pub hours: String,
    pub notes: String,
    pub done: String,
}

impl TryFrom<TaskForm> for TaskInput {
    type Error = FieldErrors;

    /// Every field read; when any does not read, the message of each one that does not.
    fn try_from(form: TaskForm) -> Result<TaskInput, FieldErrors> {
        let errors = problems(&form);
        match parsed(&form) {
            Some(input) if errors.is_empty() => Ok(input),
            _ => Err(errors),
        }
    }
}

impl From<&Task> for TaskForm {
    /// The form filled in with a stored task: where editing it starts.
    fn from(task: &Task) -> TaskForm {
        TaskForm {
            project_id: form::shown(&task.project_id),
            title: String::clone(&task.title),
            due_on: form::shown(&task.due_on),
            hours: form::shown(&task.hours),
            notes: form::shown_optional(&task.notes, String::clone),
            done: form::shown_bool(&task.done),
            // shown
            return_to: String::new(),
        }
    }
}

impl TaskForm {
    /// A blank form that keeps only this one's references and `return_to`: what a form hosted on
    /// another page starts from after an add, so the next task goes to the same rows.
    pub fn with_references_only(&self) -> TaskForm {
        TaskForm {
            return_to: self.return_to.clone(),
            project_id: self.project_id.clone(),
            ..TaskForm::default()
        }
    }

    /// The form as the browser would send it, field name and text: what a route test posts.
    #[cfg(test)]
    pub fn pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("project_id", self.project_id.clone()),
            ("title", self.title.clone()),
            ("due_on", self.due_on.clone()),
            ("hours", self.hours.clone()),
            ("notes", self.notes.clone()),
            ("done", self.done.clone()),
            // pairs
        ]
    }
}

/// Each field that does not read, with its message.
fn problems(form: &TaskForm) -> FieldErrors {
    FieldErrors::from_problems([
        ("project_id", form::id::<ProjectId>(&form.project_id).err()),
        ("title", form::text(&form.title).err()),
        ("due_on", form::date(&form.due_on).err()),
        ("hours", form::float(&form.hours).err()),
        ("notes", form::optional(&form.notes, form::text).err()),
        ("done", form::boolean(&form.done).err()),
        // problems
    ])
}

/// The input, when every field reads.
fn parsed(form: &TaskForm) -> Option<TaskInput> {
    Some(TaskInput {
        project_id: form::id::<ProjectId>(&form.project_id).ok()?,
        title: form::text(&form.title).ok()?,
        due_on: form::date(&form.due_on).ok()?,
        hours: form::float(&form.hours).ok()?,
        notes: form::optional(&form.notes, form::text).ok()?,
        done: form::boolean(&form.done).ok()?,
        // parsed
    })
}

/// The choices the form's `<select>`s offer: the person's own rows, one list per reference.
#[derive(Debug, Clone, Default)]
pub struct TaskFormOptions {
    pub project: crate::shared::form::Choices,
}

/// The form as a table row: blank to add a new task, filled in to edit one, with each
/// field's messages after a try that did not read.
#[derive(Template, WebTemplate)]
#[template(path = "features/tasks/adapters/components/task_form.html")]
pub struct TaskFormRow {
    pub form: TaskForm,
    pub errors: FieldErrors,
    /// Where it sends: the list's address to add, the row's address to edit.
    pub action: String,
    /// `post` to add, `put` to edit.
    pub method: &'static str,
    pub options: TaskFormOptions,
    /// The row's element id: `task-new`, or the edited row's own, so the swap keeps it.
    pub row_id: String,
    /// The id of the row's `<form>`, which each of its inputs names.
    pub form_id: String,
}

impl TaskFormRow {
    /// The blank form that adds a new task, sent to `action`, the list's address.
    pub fn to_add(action: &str, options: TaskFormOptions) -> TaskFormRow {
        TaskFormRow::drawn(
            TaskForm::default(),
            action,
            "post",
            options,
            "task-new".to_string(),
        )
    }

    /// The form that edits the task `id`, filled in with `form`, sent to `action`, the
    /// row's address.
    pub fn to_edit(
        id: TaskId,
        form: TaskForm,
        action: &str,
        options: TaskFormOptions,
    ) -> TaskFormRow {
        TaskFormRow::drawn(form, action, "put", options, format!("task-{id}"))
    }

    /// This form with `form`'s values: a page that hosts the add form fills in what it already
    /// knows, such as the row the new task belongs to.
    ///
    /// Example: `to_add(action, options).prefilled(form)`, with `form` the default but one
    /// reference set.
    pub fn prefilled(self, form: TaskForm) -> TaskFormRow {
        TaskFormRow { form, ..self }
    }

    /// This form sending the person back to `path` after an add (a hidden `return_to`), rather
    /// than to the list: the page that hosts it.
    ///
    /// Example: `to_add("/tasks", options).returning_to("/projects/7")` adds a task, then shows
    /// `/projects/7` again.
    pub fn returning_to(self, path: &str) -> TaskFormRow {
        let form = TaskForm {
            return_to: path.to_string(),
            ..self.form
        };
        TaskFormRow { form, ..self }
    }

    /// The blank form to show after `sent` was added. When `sent` came from a page on this site
    /// (its `return_to` passes `htmx::local_path`), it keeps `sent`'s references and goes back
    /// to that page again; otherwise it stays blank.
    ///
    /// Example: a task added from `/projects/7` gives a form with the same project,
    /// returning to `/projects/7`; one whose `return_to` is `//evil.example` gives a blank form.
    pub fn after_adding(self, sent: &TaskForm) -> TaskFormRow {
        match htmx::local_path(&sent.return_to) {
            Some(path) => self
                .prefilled(sent.with_references_only())
                .returning_to(path),
            None => self,
        }
    }

    fn drawn(
        form: TaskForm,
        action: &str,
        method: &'static str,
        options: TaskFormOptions,
        row_id: String,
    ) -> TaskFormRow {
        TaskFormRow {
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
#[path = "task_form_test.rs"]
mod tests;
