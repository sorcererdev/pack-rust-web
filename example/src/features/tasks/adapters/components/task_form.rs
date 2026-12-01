//! The task form: what the browser sends, read into a `TaskInput` with a
//! message for every field that does not read, and the form as a page draws it.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::features::projects::domain::project::ProjectId;
use crate::features::tasks::domain::task::Task;
use crate::features::tasks::domain::task::TaskInput;
use crate::shared::form::{self, FieldErrors};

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

/// The form as a page draws it: blank to add a new task (a plain post), filled in
/// to edit one (sent by htmx as a `PUT`), with each field's messages after a try that did not
/// read.
#[derive(Template, WebTemplate)]
#[template(path = "features/tasks/adapters/components/task_form.html")]
pub struct TaskFormView {
    pub form: TaskForm,
    pub errors: FieldErrors,
    /// Where it sends: the list's address to add, the task's own address to edit.
    pub action: String,
    /// How it sends: `Sends::Post` to add, `Sends::Put` to edit.
    pub sends: Sends,
    pub options: TaskFormOptions,
    /// Where Cancel goes; empty for no Cancel link (a form hosted on another page).
    pub cancel: String,
}

/// How a task form sends: a plain `<form method="post">`, or htmx's `hx-put`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sends {
    Post,
    Put,
}

impl TaskFormView {
    /// The blank form that adds a new task, posted to `action` (the list's
    /// address), with Cancel going to `cancel` (none when it is empty).
    ///
    /// Example: the new page of projects draws `to_add("/projects", "/projects", options)`.
    pub fn to_add(action: &str, cancel: &str, options: TaskFormOptions) -> TaskFormView {
        TaskFormView {
            form: TaskForm::default(),
            errors: FieldErrors::default(),
            action: action.to_string(),
            sends: Sends::Post,
            options,
            cancel: cancel.to_string(),
        }
    }

    /// The form that edits a task, filled in with `form`, sent with `PUT` to
    /// `action` (its own address), where Cancel goes back to as well.
    pub fn to_edit(action: &str, form: TaskForm, options: TaskFormOptions) -> TaskFormView {
        TaskFormView {
            form,
            sends: Sends::Put,
            ..TaskFormView::to_add(action, action, options)
        }
    }

    /// This form with `form`'s values: what a person sent, kept when it comes back with its
    /// messages, or what a page that hosts the add form knows already (the row the new
    /// task belongs to).
    ///
    /// Example: `to_add(action, "", options).prefilled(form)`, with `form` the default but one
    /// reference set.
    pub fn prefilled(self, form: TaskForm) -> TaskFormView {
        TaskFormView { form, ..self }
    }

    /// This form sending the person back to `path` after an add (a hidden `return_to`), rather
    /// than to the list: the page that hosts it.
    ///
    /// Example: `to_add("/tasks", "", options).returning_to("/projects/7")` adds a task, then
    /// shows `/projects/7` again.
    pub fn returning_to(self, path: &str) -> TaskFormView {
        let form = TaskForm {
            return_to: path.to_string(),
            ..self.form
        };
        TaskFormView { form, ..self }
    }

    /// This form with `errors` beside its fields: what comes back, `422`, after a try that did
    /// not read or broke a rule.
    pub fn with_errors(self, errors: FieldErrors) -> TaskFormView {
        TaskFormView { errors, ..self }
    }
}

#[cfg(test)]
#[path = "task_form_test.rs"]
mod tests;
