//! The Workout page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::workouts::domain::workout::Workout;
use crate::shared::layout::Layout;

/// One workout: its day, when it started, and its notes.
#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/pages/workout_show.html")]
pub struct WorkoutShowPage {
    pub layout: Layout,
    pub workout: Workout,
}
