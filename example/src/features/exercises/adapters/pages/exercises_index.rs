//! The exercises page: the person's exercises, a page at a time, under the form
//! that adds one.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::exercises::adapters::components::exercise_form::ExerciseForm;
use crate::features::exercises::adapters::components::exercise_form::ExerciseFormOptions;
use crate::features::exercises::adapters::components::exercise_form::ExerciseFormRow;
use crate::features::exercises::domain::exercise::Exercise;
use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;
use crate::shared::paging::Listing;

/// The page's fields after `listing` are the add form's, by the names its template uses: the
/// page includes that template (and the row's, once per row) rather than rendering it apart.
#[derive(Template, WebTemplate)]
#[template(path = "features/exercises/adapters/pages/exercises_index.html")]
pub struct ExercisesIndexPage {
    pub layout: Layout,
    pub listing: Listing<Exercise>,
    pub form: ExerciseForm,
    pub errors: FieldErrors,
    pub action: String,
    pub method: &'static str,
    pub options: ExerciseFormOptions,
    pub row_id: String,
    pub form_id: String,
}

impl ExercisesIndexPage {
    /// The page for `listing`, with `new_row` as its add form.
    pub fn new(
        layout: Layout,
        listing: Listing<Exercise>,
        new_row: ExerciseFormRow,
    ) -> ExercisesIndexPage {
        let ExerciseFormRow {
            form,
            errors,
            action,
            method,
            options,
            row_id,
            form_id,
        } = new_row;
        ExercisesIndexPage {
            layout,
            listing,
            form,
            errors,
            action,
            method,
            options,
            row_id,
            form_id,
        }
    }
}
