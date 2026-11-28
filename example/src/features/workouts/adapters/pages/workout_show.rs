//! The Workout page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::workouts::adapters::components::set_form::SetForm;
use crate::features::workouts::adapters::components::set_form::SetFormOptions;
use crate::features::workouts::adapters::components::set_form::SetFormRow;
use crate::features::workouts::domain::workout::Workout;
use crate::shared::layout::Layout;

/// One workout: its day, when it started, its notes, and the form that adds a set to it.
#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/pages/workout_show.html")]
pub struct WorkoutShowPage {
    pub layout: Layout,
    pub workout: Workout,
    pub set_form: SetFormRow,
}

/// The form that adds a set on this page, posting to `/sets`: its
/// workout is `workout`, filled in already, and after each add the person
/// comes back to `here`, this page's own path.
///
/// Example: on the page at `/workouts/7`, `set_form_row(options, id, "/workouts/7")`.
pub fn set_form_row(
    options: SetFormOptions,
    workout: impl std::fmt::Display,
    here: &str,
) -> SetFormRow {
    let form = SetForm {
        workout_id: workout.to_string(),
        ..SetForm::default()
    };
    SetFormRow::to_add("/sets", options)
        .prefilled(form)
        .returning_to(here)
}

#[cfg(test)]
#[path = "workout_show_test.rs"]
mod tests;
