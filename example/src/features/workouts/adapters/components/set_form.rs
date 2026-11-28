//! The set form: what the browser sends, read into a `SetInput` with a
//! message for every field that does not read, and the form drawn as a table row.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::features::exercises::domain::exercise::ExerciseId;
use crate::features::workouts::domain::set::Set;
use crate::features::workouts::domain::set::SetId;
use crate::features::workouts::domain::set::SetInput;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::shared::form::{self, FieldErrors};
use crate::shared::htmx;

/// The form as the browser sends it: every field as text. An unticked checkbox sends nothing,
/// so a field that is not sent is empty. `return_to` is not a field of the model: a form hosted
/// on another page carries that page's path there, to go back to after an add.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SetForm {
    pub return_to: String,
    pub workout_id: String,
    pub exercise_id: String,
    pub reps: String,
    pub weight_kg: String,
    pub rpe: String,
}

impl TryFrom<SetForm> for SetInput {
    type Error = FieldErrors;

    /// Every field read; when any does not read, the message of each one that does not.
    fn try_from(form: SetForm) -> Result<SetInput, FieldErrors> {
        let errors = problems(&form);
        match parsed(&form) {
            Some(input) if errors.is_empty() => Ok(input),
            _ => Err(errors),
        }
    }
}

impl From<&Set> for SetForm {
    /// The form filled in with a stored set: where editing it starts.
    fn from(set: &Set) -> SetForm {
        SetForm {
            workout_id: form::shown(&set.workout_id),
            exercise_id: form::shown(&set.exercise_id),
            reps: form::shown(&set.reps),
            weight_kg: form::shown(&set.weight_kg),
            rpe: form::shown_optional(&set.rpe, form::shown),
            // shown
            return_to: String::new(),
        }
    }
}

impl SetForm {
    /// A blank form that keeps only this one's references and `return_to`: what a form hosted on
    /// another page starts from after an add, so the next set goes to the same rows.
    pub fn with_references_only(&self) -> SetForm {
        SetForm {
            return_to: self.return_to.clone(),
            workout_id: self.workout_id.clone(),
            exercise_id: self.exercise_id.clone(),
            ..SetForm::default()
        }
    }

    /// The form as the browser would send it, field name and text: what a route test posts.
    #[cfg(test)]
    pub fn pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("workout_id", self.workout_id.clone()),
            ("exercise_id", self.exercise_id.clone()),
            ("reps", self.reps.clone()),
            ("weight_kg", self.weight_kg.clone()),
            ("rpe", self.rpe.clone()),
            // pairs
        ]
    }
}

/// Each field that does not read, with its message.
fn problems(form: &SetForm) -> FieldErrors {
    FieldErrors::from_problems([
        ("workout_id", form::id::<WorkoutId>(&form.workout_id).err()),
        (
            "exercise_id",
            form::id::<ExerciseId>(&form.exercise_id).err(),
        ),
        ("reps", form::int(&form.reps).err()),
        ("weight_kg", form::float(&form.weight_kg).err()),
        ("rpe", form::optional(&form.rpe, form::float).err()),
        // problems
    ])
}

/// The input, when every field reads.
fn parsed(form: &SetForm) -> Option<SetInput> {
    Some(SetInput {
        workout_id: form::id::<WorkoutId>(&form.workout_id).ok()?,
        exercise_id: form::id::<ExerciseId>(&form.exercise_id).ok()?,
        reps: form::int(&form.reps).ok()?,
        weight_kg: form::float(&form.weight_kg).ok()?,
        rpe: form::optional(&form.rpe, form::float).ok()?,
        // parsed
    })
}

/// The choices the form's `<select>`s offer: the person's own rows, one list per reference.
#[derive(Debug, Clone, Default)]
pub struct SetFormOptions {
    pub workout: crate::shared::form::Choices,
    pub exercise: crate::shared::form::Choices,
}

/// The form as a table row: blank to add a new set, filled in to edit one, with each
/// field's messages after a try that did not read.
#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/components/set_form.html")]
pub struct SetFormRow {
    pub form: SetForm,
    pub errors: FieldErrors,
    /// Where it sends: the list's address to add, the row's address to edit.
    pub action: String,
    /// `post` to add, `put` to edit.
    pub method: &'static str,
    pub options: SetFormOptions,
    /// The row's element id: `set-new`, or the edited row's own, so the swap keeps it.
    pub row_id: String,
    /// The id of the row's `<form>`, which each of its inputs names.
    pub form_id: String,
}

impl SetFormRow {
    /// The blank form that adds a new set, sent to `action`, the list's address.
    pub fn to_add(action: &str, options: SetFormOptions) -> SetFormRow {
        SetFormRow::drawn(
            SetForm::default(),
            action,
            "post",
            options,
            "set-new".to_string(),
        )
    }

    /// The form that edits the set `id`, filled in with `form`, sent to `action`, the
    /// row's address.
    pub fn to_edit(id: SetId, form: SetForm, action: &str, options: SetFormOptions) -> SetFormRow {
        SetFormRow::drawn(form, action, "put", options, format!("set-{id}"))
    }

    /// This form with `form`'s values: a page that hosts the add form fills in what it already
    /// knows, such as the row the new set belongs to.
    ///
    /// Example: `to_add(action, options).prefilled(form)`, with `form` the default but one
    /// reference set.
    pub fn prefilled(self, form: SetForm) -> SetFormRow {
        SetFormRow { form, ..self }
    }

    /// This form sending the person back to `path` after an add (a hidden `return_to`), rather
    /// than to the list: the page that hosts it.
    ///
    /// Example: `to_add("/sets", options).returning_to("/workouts/7")` adds a set, then shows
    /// `/workouts/7` again.
    pub fn returning_to(self, path: &str) -> SetFormRow {
        let form = SetForm {
            return_to: path.to_string(),
            ..self.form
        };
        SetFormRow { form, ..self }
    }

    /// The blank form to show after `sent` was added. When `sent` came from a page on this site
    /// (its `return_to` passes `htmx::local_path`), it keeps `sent`'s references and goes back
    /// to that page again; otherwise it stays blank.
    ///
    /// Example: a set added from `/workouts/7` gives a form with the same workout and exercise,
    /// returning to `/workouts/7`; one whose `return_to` is `//evil.example` gives a blank form.
    pub fn after_adding(self, sent: &SetForm) -> SetFormRow {
        match htmx::local_path(&sent.return_to) {
            Some(path) => self
                .prefilled(sent.with_references_only())
                .returning_to(path),
            None => self,
        }
    }

    fn drawn(
        form: SetForm,
        action: &str,
        method: &'static str,
        options: SetFormOptions,
        row_id: String,
    ) -> SetFormRow {
        SetFormRow {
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
#[path = "set_form_test.rs"]
mod tests;
