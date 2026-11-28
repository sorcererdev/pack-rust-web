//! The exercise row component: one exercise as a table row, an htmx fragment,
//! never a whole page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::exercises::adapters::components::exercise_form::ExerciseFormOptions;
use crate::features::exercises::domain::exercise::Exercise;

/// The field is named like the index page's loop variable, so the page includes the same
/// template once per row.
#[derive(Template, WebTemplate)]
#[template(path = "features/exercises/adapters/components/exercise_row.html")]
pub struct ExerciseRow {
    pub exercise: Exercise,
    /// The form's choices, which name the rows its references point at.
    pub options: ExerciseFormOptions,
}
