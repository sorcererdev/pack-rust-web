//! The page that makes a new workout: a plain form posted to `/workouts`.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::workouts::adapters::pages::workout_show::{WorkoutOptions, WorkoutProblem};
use crate::features::workouts::adapters::workout_routes::CreateWorkoutForm;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/pages/workout_new.html")]
pub struct WorkoutNewPage {
    pub layout: Layout,
    /// What was typed: blank at first, kept when the form comes back with its messages.
    pub form: CreateWorkoutForm,
    pub problem: WorkoutProblem,
    pub options: WorkoutOptions,
}
