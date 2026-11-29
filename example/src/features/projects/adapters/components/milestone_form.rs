//! The milestone form: what the browser sends, read into a `MilestoneInput` with a
//! message for every field that does not read, and the form drawn as a table row.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::features::projects::domain::milestone::Milestone;
use crate::features::projects::domain::milestone::MilestoneId;
use crate::features::projects::domain::milestone::MilestoneInput;
use crate::features::projects::domain::project::ProjectId;
use crate::shared::form::{self, FieldErrors};
use crate::shared::htmx;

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
    /// A blank form that keeps only this one's references and `return_to`: what a form hosted on
    /// another page starts from after an add, so the next milestone goes to the same rows.
    pub fn with_references_only(&self) -> MilestoneForm {
        MilestoneForm {
            return_to: self.return_to.clone(),
            project_id: self.project_id.clone(),
            ..MilestoneForm::default()
        }
    }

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

/// The form as a table row: blank to add a new milestone, filled in to edit one, with each
/// field's messages after a try that did not read.
#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/components/milestone_form.html")]
pub struct MilestoneFormRow {
    pub form: MilestoneForm,
    pub errors: FieldErrors,
    /// Where it sends: the list's address to add, the row's address to edit.
    pub action: String,
    /// `post` to add, `put` to edit.
    pub method: &'static str,
    pub options: MilestoneFormOptions,
    /// The row's element id: `milestone-new`, or the edited row's own, so the swap keeps it.
    pub row_id: String,
    /// The id of the row's `<form>`, which each of its inputs names.
    pub form_id: String,
}

impl MilestoneFormRow {
    /// The blank form that adds a new milestone, sent to `action`, the list's address.
    pub fn to_add(action: &str, options: MilestoneFormOptions) -> MilestoneFormRow {
        MilestoneFormRow::drawn(
            MilestoneForm::default(),
            action,
            "post",
            options,
            "milestone-new".to_string(),
        )
    }

    /// The form that edits the milestone `id`, filled in with `form`, sent to `action`, the
    /// row's address.
    pub fn to_edit(
        id: MilestoneId,
        form: MilestoneForm,
        action: &str,
        options: MilestoneFormOptions,
    ) -> MilestoneFormRow {
        MilestoneFormRow::drawn(form, action, "put", options, format!("milestone-{id}"))
    }

    /// This form with `form`'s values: a page that hosts the add form fills in what it already
    /// knows, such as the row the new milestone belongs to.
    ///
    /// Example: `to_add(action, options).prefilled(form)`, with `form` the default but one
    /// reference set.
    pub fn prefilled(self, form: MilestoneForm) -> MilestoneFormRow {
        MilestoneFormRow { form, ..self }
    }

    /// This form sending the person back to `path` after an add (a hidden `return_to`), rather
    /// than to the list: the page that hosts it.
    ///
    /// Example: `to_add("/tasks", options).returning_to("/projects/7")` adds a task, then shows
    /// `/projects/7` again.
    pub fn returning_to(self, path: &str) -> MilestoneFormRow {
        let form = MilestoneForm {
            return_to: path.to_string(),
            ..self.form
        };
        MilestoneFormRow { form, ..self }
    }

    /// The blank form to show after `sent` was added. When `sent` came from a page on this site
    /// (its `return_to` passes `htmx::local_path`), it keeps `sent`'s references and goes back
    /// to that page again; otherwise it stays blank.
    ///
    /// Example: a task added from `/projects/7` gives a form with the same project,
    /// returning to `/projects/7`; one whose `return_to` is `//evil.example` gives a blank form.
    pub fn after_adding(self, sent: &MilestoneForm) -> MilestoneFormRow {
        match htmx::local_path(&sent.return_to) {
            Some(path) => self
                .prefilled(sent.with_references_only())
                .returning_to(path),
            None => self,
        }
    }

    fn drawn(
        form: MilestoneForm,
        action: &str,
        method: &'static str,
        options: MilestoneFormOptions,
        row_id: String,
    ) -> MilestoneFormRow {
        MilestoneFormRow {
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
#[path = "milestone_form_test.rs"]
mod tests;
