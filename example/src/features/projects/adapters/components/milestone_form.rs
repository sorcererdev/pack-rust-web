//! The milestone form: what the browser sends, read into a `MilestoneInput` with a
//! message for every field that does not read, and the form as a page draws it.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::features::projects::domain::milestone::Milestone;
use crate::features::projects::domain::milestone::MilestoneInput;
use crate::features::projects::domain::project::ProjectId;
use crate::shared::form::{self, FieldErrors};

/// The form as the browser sends it: every field as text. An unticked checkbox sends nothing,
/// so a field that is not sent is empty. `return_to` is not a field of the model: a form hosted
/// on another page carries that page's path there, to go back to after an add.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct MilestoneForm {
    pub return_to: String,
    pub project_id: String,
    pub title: String,
    pub due_on: String,
}

impl TryFrom<MilestoneForm> for MilestoneInput {
    type Error = FieldErrors;

    /// Every field read; when any does not read, the message of each one that does not.
    fn try_from(form: MilestoneForm) -> Result<MilestoneInput, FieldErrors> {
        let errors = problems(&form);
        match parsed(&form) {
            Some(input) if errors.is_empty() => Ok(input),
            _ => Err(errors),
        }
    }
}

impl From<&Milestone> for MilestoneForm {
    /// The form filled in with a stored milestone: where editing it starts.
    fn from(milestone: &Milestone) -> MilestoneForm {
        MilestoneForm {
            project_id: form::shown(&milestone.project_id),
            title: String::clone(&milestone.title),
            due_on: form::shown_optional(&milestone.due_on, form::shown),
            // shown
            return_to: String::new(),
        }
    }
}

impl MilestoneForm {
    /// The form as the browser would send it, field name and text: what a route test posts.
    #[cfg(test)]
    pub fn pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("project_id", self.project_id.clone()),
            ("title", self.title.clone()),
            ("due_on", self.due_on.clone()),
            // pairs
        ]
    }
}

/// Each field that does not read, with its message.
fn problems(form: &MilestoneForm) -> FieldErrors {
    FieldErrors::from_problems([
        ("project_id", form::id::<ProjectId>(&form.project_id).err()),
        ("title", form::text(&form.title).err()),
        ("due_on", form::optional(&form.due_on, form::date).err()),
        // problems
    ])
}

/// The input, when every field reads.
fn parsed(form: &MilestoneForm) -> Option<MilestoneInput> {
    Some(MilestoneInput {
        project_id: form::id::<ProjectId>(&form.project_id).ok()?,
        title: form::text(&form.title).ok()?,
        due_on: form::optional(&form.due_on, form::date).ok()?,
        // parsed
    })
}

/// The choices the form's `<select>`s offer: the person's own rows, one list per reference.
#[derive(Debug, Clone, Default)]
pub struct MilestoneFormOptions {
    pub project: crate::shared::form::Choices,
}

/// The form as a page draws it: blank to add a new milestone (a plain post), filled in
/// to edit one (sent by htmx as a `PUT`), with each field's messages after a try that did not
/// read.
#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/components/milestone_form.html")]
pub struct MilestoneFormView {
    pub form: MilestoneForm,
    pub errors: FieldErrors,
    /// Where it sends: the list's address to add, the milestone's own address to edit.
    pub action: String,
    /// How it sends: `Sends::Post` to add, `Sends::Put` to edit.
    pub sends: Sends,
    pub options: MilestoneFormOptions,
    /// Where Cancel goes; empty for no Cancel link (a form hosted on another page).
    pub cancel: String,
}

/// How a milestone form sends: a plain `<form method="post">`, or htmx's `hx-put`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sends {
    Post,
    Put,
}

impl MilestoneFormView {
    /// The blank form that adds a new milestone, posted to `action` (the list's
    /// address), with Cancel going to `cancel` (none when it is empty).
    ///
    /// Example: the new page of projects draws `to_add("/projects", "/projects", options)`.
    pub fn to_add(action: &str, cancel: &str, options: MilestoneFormOptions) -> MilestoneFormView {
        MilestoneFormView {
            form: MilestoneForm::default(),
            errors: FieldErrors::default(),
            action: action.to_string(),
            sends: Sends::Post,
            options,
            cancel: cancel.to_string(),
        }
    }

    /// The form that edits a milestone, filled in with `form`, sent with `PUT` to
    /// `action` (its own address), where Cancel goes back to as well.
    pub fn to_edit(
        action: &str,
        form: MilestoneForm,
        options: MilestoneFormOptions,
    ) -> MilestoneFormView {
        MilestoneFormView {
            form,
            sends: Sends::Put,
            ..MilestoneFormView::to_add(action, action, options)
        }
    }

    /// This form with `form`'s values: what a person sent, kept when it comes back with its
    /// messages, or what a page that hosts the add form knows already (the row the new
    /// milestone belongs to).
    ///
    /// Example: `to_add(action, "", options).prefilled(form)`, with `form` the default but one
    /// reference set.
    pub fn prefilled(self, form: MilestoneForm) -> MilestoneFormView {
        MilestoneFormView { form, ..self }
    }

    /// This form sending the person back to `path` after an add (a hidden `return_to`), rather
    /// than to the list: the page that hosts it.
    ///
    /// Example: `to_add("/tasks", "", options).returning_to("/projects/7")` adds a task, then
    /// shows `/projects/7` again.
    pub fn returning_to(self, path: &str) -> MilestoneFormView {
        let form = MilestoneForm {
            return_to: path.to_string(),
            ..self.form
        };
        MilestoneFormView { form, ..self }
    }

    /// This form with `errors` beside its fields: what comes back, `422`, after a try that did
    /// not read or broke a rule.
    pub fn with_errors(self, errors: FieldErrors) -> MilestoneFormView {
        MilestoneFormView { errors, ..self }
    }
}

#[cfg(test)]
#[path = "milestone_form_test.rs"]
mod tests;
