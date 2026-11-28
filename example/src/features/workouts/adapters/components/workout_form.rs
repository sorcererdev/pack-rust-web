//! The workout form: what the browser sends, read into a `WorkoutInput` with a
//! message for every field that does not read, and the form drawn as a table row.

use askama::Template;
use askama_web::WebTemplate;
use serde::Deserialize;

use crate::features::workouts::domain::workout::Workout;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::features::workouts::domain::workout::WorkoutInput;
use crate::shared::form::{self, FieldErrors};

/// The form as the browser sends it: every field as text. An unticked checkbox sends nothing,
/// so a field that is not sent is empty.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct WorkoutForm {
    pub performed_on: String,
    pub started_at: String,
    pub notes: String,
}

impl TryFrom<WorkoutForm> for WorkoutInput {
    type Error = FieldErrors;

    /// Every field read; when any does not read, the message of each one that does not.
    fn try_from(form: WorkoutForm) -> Result<WorkoutInput, FieldErrors> {
        let errors = problems(&form);
        match parsed(&form) {
            Some(input) if errors.is_empty() => Ok(input),
            _ => Err(errors),
        }
    }
}

impl From<&Workout> for WorkoutForm {
    /// The form filled in with a stored workout: where editing it starts.
    fn from(workout: &Workout) -> WorkoutForm {
        WorkoutForm {
            performed_on: form::shown(&workout.performed_on),
            started_at: form::shown_optional(&workout.started_at, form::shown_datetime),
            notes: form::shown_optional(&workout.notes, String::clone),
            // shown
        }
    }
}

impl WorkoutForm {
    /// The form as the browser would send it, field name and text: what a route test posts.
    #[cfg(test)]
    pub fn pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("performed_on", self.performed_on.clone()),
            ("started_at", self.started_at.clone()),
            ("notes", self.notes.clone()),
            // pairs
        ]
    }
}

/// Each field that does not read, with its message.
fn problems(form: &WorkoutForm) -> FieldErrors {
    FieldErrors::from_problems([
        ("performed_on", form::date(&form.performed_on).err()),
        (
            "started_at",
            form::optional(&form.started_at, form::datetime).err(),
        ),
        ("notes", form::optional(&form.notes, form::text).err()),
        // problems
    ])
}

/// The input, when every field reads.
fn parsed(form: &WorkoutForm) -> Option<WorkoutInput> {
    Some(WorkoutInput {
        performed_on: form::date(&form.performed_on).ok()?,
        started_at: form::optional(&form.started_at, form::datetime).ok()?,
        notes: form::optional(&form.notes, form::text).ok()?,
        // parsed
    })
}

/// The choices the form's `<select>`s offer: the person's own rows, one list per reference.
#[derive(Debug, Clone, Default)]
pub struct WorkoutFormOptions {}

/// The form as a table row: blank to add a new workout, filled in to edit one, with each
/// field's messages after a try that did not read.
#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/components/workout_form.html")]
pub struct WorkoutFormRow {
    pub form: WorkoutForm,
    pub errors: FieldErrors,
    /// Where it sends: the list's address to add, the row's address to edit.
    pub action: String,
    /// `post` to add, `put` to edit.
    pub method: &'static str,
    pub options: WorkoutFormOptions,
    /// The row's element id: `workout-new`, or the edited row's own, so the swap keeps it.
    pub row_id: String,
    /// The id of the row's `<form>`, which each of its inputs names.
    pub form_id: String,
}

impl WorkoutFormRow {
    /// The blank form that adds a new workout, sent to `action`, the list's address.
    pub fn to_add(action: &str, options: WorkoutFormOptions) -> WorkoutFormRow {
        WorkoutFormRow::drawn(
            WorkoutForm::default(),
            action,
            "post",
            options,
            "workout-new".to_string(),
        )
    }

    /// The form that edits the workout `id`, filled in with `form`, sent to `action`, the
    /// row's address.
    pub fn to_edit(
        id: WorkoutId,
        form: WorkoutForm,
        action: &str,
        options: WorkoutFormOptions,
    ) -> WorkoutFormRow {
        WorkoutFormRow::drawn(form, action, "put", options, format!("workout-{id}"))
    }

    fn drawn(
        form: WorkoutForm,
        action: &str,
        method: &'static str,
        options: WorkoutFormOptions,
        row_id: String,
    ) -> WorkoutFormRow {
        WorkoutFormRow {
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
#[path = "workout_form_test.rs"]
mod tests;
