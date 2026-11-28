//! The exercise row component: an htmx fragment, never a whole page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::exercises::domain::exercise::Exercise;

#[derive(Template, WebTemplate)]
#[template(path = "features/exercises/adapters/components/exercise_row.html")]
pub struct ExerciseRow {
    pub exercise: Exercise,
}
