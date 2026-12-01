//! The page that makes a new exercise: a plain form posted to `/exercises`.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::exercises::adapters::exercise_routes::CreateExerciseForm;
use crate::features::exercises::adapters::pages::exercise_show::{
    ExerciseOptions, ExerciseProblem,
};
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/exercises/adapters/pages/exercise_new.html")]
pub struct ExerciseNewPage {
    pub layout: Layout,
    /// What was typed: blank at first, kept when the form comes back with its messages.
    pub form: CreateExerciseForm,
    pub problem: ExerciseProblem,
    pub options: ExerciseOptions,
}
