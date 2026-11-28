//! The workout row component: one workout as a table row, an htmx fragment,
//! never a whole page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::workouts::adapters::components::workout_form::WorkoutFormOptions;
use crate::features::workouts::domain::workout::Workout;

/// The field is named like the index page's loop variable, so the page includes the same
/// template once per row.
#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/components/workout_row.html")]
pub struct WorkoutRow {
    pub workout: Workout,
    /// The form's choices, which name the rows its references point at.
    pub options: WorkoutFormOptions,
}
