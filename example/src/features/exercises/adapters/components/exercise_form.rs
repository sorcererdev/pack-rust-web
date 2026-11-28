//! The exercise form: what the browser sends, read into a `ExerciseInput` with a
//! message for every field that does not read, and the form drawn as a table row.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::features::exercises::domain::exercise::Exercise;
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::exercises::domain::exercise::ExerciseInput;
use crate::shared::form::{self, FieldErrors};
use crate::shared::htmx;

/// The form as the browser sends it: every field as text. An unticked checkbox sends nothing,
/// so a field that is not sent is empty. `return_to` is not a field of the model: a form hosted
/// on another page carries that page's path there, to go back to after an add.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ExerciseForm {
    pub return_to: String,
    pub name: String,
    pub muscle_group: String,
    pub notes: String,
}

impl TryFrom<ExerciseForm> for ExerciseInput {
    type Error = FieldErrors;

    /// Every field read; when any does not read, the message of each one that does not.
    fn try_from(form: ExerciseForm) -> Result<ExerciseInput, FieldErrors> {
        let errors = problems(&form);
        match parsed(&form) {
            Some(input) if errors.is_empty() => Ok(input),
            _ => Err(errors),
        }
    }
}

impl From<&Exercise> for ExerciseForm {
    /// The form filled in with a stored exercise: where editing it starts.
    fn from(exercise: &Exercise) -> ExerciseForm {
        ExerciseForm {
            name: String::clone(&exercise.name),
            muscle_group: form::shown_optional(&exercise.muscle_group, String::clone),
            notes: form::shown_optional(&exercise.notes, String::clone),
            // shown
            return_to: String::new(),
        }
    }
}

impl ExerciseForm {
    /// A blank form that keeps only this one's references and `return_to`: what a form hosted on
    /// another page starts from after an add, so the next exercise goes to the same rows.
    pub fn with_references_only(&self) -> ExerciseForm {
        ExerciseForm {
            return_to: self.return_to.clone(),
            ..ExerciseForm::default()
        }
    }

    /// The form as the browser would send it, field name and text: what a route test posts.
    #[cfg(test)]
    pub fn pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("name", self.name.clone()),
            ("muscle_group", self.muscle_group.clone()),
            ("notes", self.notes.clone()),
            // pairs
        ]
    }
}

/// Each field that does not read, with its message.
fn problems(form: &ExerciseForm) -> FieldErrors {
    FieldErrors::from_problems([
        ("name", form::text(&form.name).err()),
        (
            "muscle_group",
            form::optional(&form.muscle_group, form::text).err(),
        ),
        ("notes", form::optional(&form.notes, form::text).err()),
        // problems
    ])
}

/// The input, when every field reads.
fn parsed(form: &ExerciseForm) -> Option<ExerciseInput> {
    Some(ExerciseInput {
        name: form::text(&form.name).ok()?,
        muscle_group: form::optional(&form.muscle_group, form::text).ok()?,
        notes: form::optional(&form.notes, form::text).ok()?,
        // parsed
    })
}

/// The choices the form's `<select>`s offer: the person's own rows, one list per reference.
#[derive(Debug, Clone, Default)]
pub struct ExerciseFormOptions {}

/// The form as a table row: blank to add a new exercise, filled in to edit one, with each
/// field's messages after a try that did not read.
#[derive(Template, WebTemplate)]
#[template(path = "features/exercises/adapters/components/exercise_form.html")]
pub struct ExerciseFormRow {
    pub form: ExerciseForm,
    pub errors: FieldErrors,
    /// Where it sends: the list's address to add, the row's address to edit.
    pub action: String,
    /// `post` to add, `put` to edit.
    pub method: &'static str,
    pub options: ExerciseFormOptions,
    /// The row's element id: `exercise-new`, or the edited row's own, so the swap keeps it.
    pub row_id: String,
    /// The id of the row's `<form>`, which each of its inputs names.
    pub form_id: String,
}

impl ExerciseFormRow {
    /// The blank form that adds a new exercise, sent to `action`, the list's address.
    pub fn to_add(action: &str, options: ExerciseFormOptions) -> ExerciseFormRow {
        ExerciseFormRow::drawn(
            ExerciseForm::default(),
            action,
            "post",
            options,
            "exercise-new".to_string(),
        )
    }

    /// The form that edits the exercise `id`, filled in with `form`, sent to `action`, the
    /// row's address.
    pub fn to_edit(
        id: ExerciseId,
        form: ExerciseForm,
        action: &str,
        options: ExerciseFormOptions,
    ) -> ExerciseFormRow {
        ExerciseFormRow::drawn(form, action, "put", options, format!("exercise-{id}"))
    }

    /// This form with `form`'s values: a page that hosts the add form fills in what it already
    /// knows, such as the row the new exercise belongs to.
    ///
    /// Example: `to_add(action, options).prefilled(form)`, with `form` the default but one
    /// reference set.
    pub fn prefilled(self, form: ExerciseForm) -> ExerciseFormRow {
        ExerciseFormRow { form, ..self }
    }

    /// This form sending the person back to `path` after an add (a hidden `return_to`), rather
    /// than to the list: the page that hosts it.
    ///
    /// Example: `to_add("/sets", options).returning_to("/workouts/7")` adds a set, then shows
    /// `/workouts/7` again.
    pub fn returning_to(self, path: &str) -> ExerciseFormRow {
        let form = ExerciseForm {
            return_to: path.to_string(),
            ..self.form
        };
        ExerciseFormRow { form, ..self }
    }

    /// The blank form to show after `sent` was added. When `sent` came from a page on this site
    /// (its `return_to` passes `htmx::local_path`), it keeps `sent`'s references and goes back
    /// to that page again; otherwise it stays blank.
    ///
    /// Example: a set added from `/workouts/7` gives a form with the same workout and exercise,
    /// returning to `/workouts/7`; one whose `return_to` is `//evil.example` gives a blank form.
    pub fn after_adding(self, sent: &ExerciseForm) -> ExerciseFormRow {
        match htmx::local_path(&sent.return_to) {
            Some(path) => self
                .prefilled(sent.with_references_only())
                .returning_to(path),
            None => self,
        }
    }

    fn drawn(
        form: ExerciseForm,
        action: &str,
        method: &'static str,
        options: ExerciseFormOptions,
        row_id: String,
    ) -> ExerciseFormRow {
        ExerciseFormRow {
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
#[path = "exercise_form_test.rs"]
mod tests;
