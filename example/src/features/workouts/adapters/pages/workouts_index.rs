//! The list of the person's workouts, each linking to its page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::workouts::domain::workout::Workout;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/pages/workouts_index.html")]
pub struct WorkoutsIndexPage {
    pub layout: Layout,
    /// Newest first.
    pub rows: Vec<Workout>,
}
