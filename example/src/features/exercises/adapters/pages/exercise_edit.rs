//! The page that edits a exercise: its form, sent by htmx as a `PUT` to the exercise's address.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::exercises::adapters::exercise_routes::UpdateExerciseForm;
use crate::features::exercises::adapters::pages::exercise_show::{
    ExerciseOptions, ExerciseProblem,
};
use crate::features::exercises::domain::exercise::ExerciseId;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/exercises/adapters/pages/exercise_edit.html")]
pub struct ExerciseEditPage {
    pub layout: Layout,
    pub id: ExerciseId,
    /// The stored values at first, what was typed when the form comes back with its messages.
    pub form: UpdateExerciseForm,
    pub problem: ExerciseProblem,
    pub options: ExerciseOptions,
}
