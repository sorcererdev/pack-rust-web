//! The list of every exercise, each linking to its page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::exercises::domain::exercise::Exercise;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/exercises/adapters/pages/exercises_index.html")]
pub struct ExercisesIndexPage {
    pub layout: Layout,
    /// Newest first.
    pub rows: Vec<Exercise>,
}
