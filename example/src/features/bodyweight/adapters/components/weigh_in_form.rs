//! The weigh in form: what the browser sends, read into a `WeighInInput` with a
//! message for every field that does not read, and the form drawn as a table row.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::features::bodyweight::domain::weigh_in::WeighIn;
use crate::features::bodyweight::domain::weigh_in::WeighInId;
use crate::features::bodyweight::domain::weigh_in::WeighInInput;
use crate::shared::form::{self, FieldErrors};
use crate::shared::htmx;

/// The form as the browser sends it: every field as text. An unticked checkbox sends nothing,
/// so a field that is not sent is empty. `return_to` is not a field of the model: a form hosted
/// on another page carries that page's path there, to go back to after an add.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct WeighInForm {
    pub return_to: String,
    pub measured_on: String,
    pub kg: String,
    pub note: String,
    pub fasted: String,
}

impl TryFrom<WeighInForm> for WeighInInput {
    type Error = FieldErrors;

    /// Every field read; when any does not read, the message of each one that does not.
    fn try_from(form: WeighInForm) -> Result<WeighInInput, FieldErrors> {
        let errors = problems(&form);
        match parsed(&form) {
            Some(input) if errors.is_empty() => Ok(input),
            _ => Err(errors),
        }
    }
}

impl From<&WeighIn> for WeighInForm {
    /// The form filled in with a stored weigh in: where editing it starts.
    fn from(weigh_in: &WeighIn) -> WeighInForm {
        WeighInForm {
            measured_on: form::shown(&weigh_in.measured_on),
            kg: form::shown(&weigh_in.kg),
            note: form::shown_optional(&weigh_in.note, String::clone),
            fasted: form::shown_bool(&weigh_in.fasted),
            // shown
            return_to: String::new(),
        }
    }
}

impl WeighInForm {
    /// A blank form that keeps only this one's references and `return_to`: what a form hosted on
    /// another page starts from after an add, so the next weigh in goes to the same rows.
    pub fn with_references_only(&self) -> WeighInForm {
        WeighInForm {
            return_to: self.return_to.clone(),
            ..WeighInForm::default()
        }
    }

    /// The form as the browser would send it, field name and text: what a route test posts.
    #[cfg(test)]
    pub fn pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("measured_on", self.measured_on.clone()),
            ("kg", self.kg.clone()),
            ("note", self.note.clone()),
            ("fasted", self.fasted.clone()),
            // pairs
        ]
    }
}

/// Each field that does not read, with its message.
fn problems(form: &WeighInForm) -> FieldErrors {
    FieldErrors::from_problems([
        ("measured_on", form::date(&form.measured_on).err()),
        ("kg", form::float(&form.kg).err()),
        ("note", form::optional(&form.note, form::text).err()),
        ("fasted", form::boolean(&form.fasted).err()),
        // problems
    ])
}

/// The input, when every field reads.
fn parsed(form: &WeighInForm) -> Option<WeighInInput> {
    Some(WeighInInput {
        measured_on: form::date(&form.measured_on).ok()?,
        kg: form::float(&form.kg).ok()?,
        note: form::optional(&form.note, form::text).ok()?,
        fasted: form::boolean(&form.fasted).ok()?,
        // parsed
    })
}

/// The choices the form's `<select>`s offer: the person's own rows, one list per reference.
#[derive(Debug, Clone, Default)]
pub struct WeighInFormOptions {}

/// The form as a table row: blank to add a new weigh in, filled in to edit one, with each
/// field's messages after a try that did not read.
#[derive(Template, WebTemplate)]
#[template(path = "features/bodyweight/adapters/components/weigh_in_form.html")]
pub struct WeighInFormRow {
    pub form: WeighInForm,
    pub errors: FieldErrors,
    /// Where it sends: the list's address to add, the row's address to edit.
    pub action: String,
    /// `post` to add, `put` to edit.
    pub method: &'static str,
    pub options: WeighInFormOptions,
    /// The row's element id: `weigh-in-new`, or the edited row's own, so the swap keeps it.
    pub row_id: String,
    /// The id of the row's `<form>`, which each of its inputs names.
    pub form_id: String,
}

impl WeighInFormRow {
    /// The blank form that adds a new weigh in, sent to `action`, the list's address.
    pub fn to_add(action: &str, options: WeighInFormOptions) -> WeighInFormRow {
        WeighInFormRow::drawn(
            WeighInForm::default(),
            action,
            "post",
            options,
            "weigh-in-new".to_string(),
        )
    }

    /// The form that edits the weigh in `id`, filled in with `form`, sent to `action`, the
    /// row's address.
    pub fn to_edit(
        id: WeighInId,
        form: WeighInForm,
        action: &str,
        options: WeighInFormOptions,
    ) -> WeighInFormRow {
        WeighInFormRow::drawn(form, action, "put", options, format!("weigh-in-{id}"))
    }

    /// This form with `form`'s values: a page that hosts the add form fills in what it already
    /// knows, such as the row the new weigh in belongs to.
    ///
    /// Example: `to_add(action, options).prefilled(form)`, with `form` the default but one
    /// reference set.
    pub fn prefilled(self, form: WeighInForm) -> WeighInFormRow {
        WeighInFormRow { form, ..self }
    }

    /// This form sending the person back to `path` after an add (a hidden `return_to`), rather
    /// than to the list: the page that hosts it.
    ///
    /// Example: `to_add("/sets", options).returning_to("/workouts/7")` adds a set, then shows
    /// `/workouts/7` again.
    pub fn returning_to(self, path: &str) -> WeighInFormRow {
        let form = WeighInForm {
            return_to: path.to_string(),
            ..self.form
        };
        WeighInFormRow { form, ..self }
    }

    /// The blank form to show after `sent` was added. When `sent` came from a page on this site
    /// (its `return_to` passes `htmx::local_path`), it keeps `sent`'s references and goes back
    /// to that page again; otherwise it stays blank.
    ///
    /// Example: a set added from `/workouts/7` gives a form with the same workout and exercise,
    /// returning to `/workouts/7`; one whose `return_to` is `//evil.example` gives a blank form.
    pub fn after_adding(self, sent: &WeighInForm) -> WeighInFormRow {
        match htmx::local_path(&sent.return_to) {
            Some(path) => self
                .prefilled(sent.with_references_only())
                .returning_to(path),
            None => self,
        }
    }

    fn drawn(
        form: WeighInForm,
        action: &str,
        method: &'static str,
        options: WeighInFormOptions,
        row_id: String,
    ) -> WeighInFormRow {
        WeighInFormRow {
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
#[path = "weigh_in_form_test.rs"]
mod tests;
