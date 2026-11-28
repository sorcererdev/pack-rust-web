//! The Exercises page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::exercises::domain::exercise::Exercise;
use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;

/// The person's exercises, and the form that adds one (with its problems, after a bad try).
#[derive(Template, WebTemplate)]
#[template(path = "features/exercises/adapters/pages/exercises_index.html")]
pub struct ExercisesIndexPage {
    pub layout: Layout,
    pub exercises: Vec<Exercise>,
    pub name: String,
    pub errors: FieldErrors,
}
