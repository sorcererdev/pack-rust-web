//! The page of one exercise: its values, its parts laid out, and the forms that change it.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::exercises::domain::exercise::*;
#[allow(
    unused_imports,
    reason = "a root whose forms name no other root has no select"
)]
use crate::shared::form::Choices;
use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/exercises/adapters/pages/exercise_show.html")]
pub struct ExerciseShowPage {
    pub layout: Layout,
    pub exercise: Exercise,
    /// The choices of each `<select>` of its forms.
    pub options: ExerciseOptions,
    /// Why the last form sent from this page was refused; none on a plain visit.
    pub problem: Option<ExerciseProblem>,
}

impl ExerciseShowPage {
    /// The messages of the form named `form` (a method's name, or `delete`) after it was
    /// refused; none for every other form.
    pub fn errors_for(&self, form: &str) -> FieldErrors {
        self.problem
            .as_ref()
            .filter(|problem| problem.form == form)
            .map(|problem| problem.errors.clone())
            .unwrap_or_default()
    }

    /// What the exercise said when it refused the form named `form`; empty for every other form.
    pub fn refusal_for(&self, form: &str) -> String {
        self.problem
            .as_ref()
            .filter(|problem| problem.form == form)
            .map(|problem| problem.refused.clone())
            .unwrap_or_default()
    }
}

/// The choices of each `<select>` of the exercise forms, named `<form>_<field>`: the rows of the
/// root a reference points at that the person may choose.
#[derive(Debug, Clone, Default)]
pub struct ExerciseOptions {}

/// Why a form was refused: which form (`create`, `update`, `delete` or a method's name), the
/// messages of its fields, and what the exercise said when it refused it.
#[derive(Debug, Clone, Default)]
pub struct ExerciseProblem {
    pub form: &'static str,
    pub errors: FieldErrors,
    pub refused: String,
}

impl ExerciseProblem {
    /// Fields that did not read, each with its message.
    pub fn invalid(form: &'static str, errors: FieldErrors) -> ExerciseProblem {
        ExerciseProblem {
            form,
            errors,
            ..ExerciseProblem::default()
        }
    }

    /// A reference to a row that is not the person's own, or to no row at all.
    pub fn not_yours(form: &'static str, field: &'static str) -> ExerciseProblem {
        let errors = FieldErrors::default().with(field, crate::shared::form::NOT_YOURS);
        ExerciseProblem::invalid(form, errors)
    }

    /// The exercise refused, and `refused` says why in a sentence.
    ///
    /// Example: `refused("relink", "Same list.".to_string())` shows `Same list.` by the relink form.
    pub fn refused(form: &'static str, refused: String) -> ExerciseProblem {
        ExerciseProblem {
            form,
            refused,
            ..ExerciseProblem::default()
        }
    }

    /// A delete the database refused while other rows point at the exercise.
    pub fn in_use() -> ExerciseProblem {
        ExerciseProblem {
            form: "delete",
            refused: in_use_text().to_string(),
            ..ExerciseProblem::default()
        }
    }
}

/// Why a exercise was not deleted.
fn in_use_text() -> &'static str {
    "Other rows still point at this exercise, so it was not deleted. Remove them first."
}
