//! The Workout page.

use askama::Template;
use askama_web::WebTemplate;

use crate::shared::layout::Layout;

/// Add a field for each thing the template shows.
#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/pages/workout_show.html")]
pub struct WorkoutShowPage {
    pub layout: Layout,
}
