//! The page that edits a workout: its form, sent by htmx as a `PUT` to the workout's address.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::workouts::adapters::pages::workout_show::{WorkoutOptions, WorkoutProblem};
use crate::features::workouts::adapters::workout_routes::UpdateWorkoutForm;
use crate::features::workouts::domain::workout::WorkoutId;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/pages/workout_edit.html")]
pub struct WorkoutEditPage {
    pub layout: Layout,
    pub id: WorkoutId,
    /// The stored values at first, what was typed when the form comes back with its messages.
    pub form: UpdateWorkoutForm,
    pub problem: WorkoutProblem,
    pub options: WorkoutOptions,
}
