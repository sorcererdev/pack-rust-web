//! The workouts page: the person's workouts, a page at a time, under the form
//! that adds one.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::workouts::adapters::components::workout_form::WorkoutForm;
use crate::features::workouts::adapters::components::workout_form::WorkoutFormOptions;
use crate::features::workouts::adapters::components::workout_form::WorkoutFormRow;
use crate::features::workouts::domain::workout::Workout;
use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;
use crate::shared::paging::Listing;

/// The page's fields after `listing` are the add form's, by the names its template uses: the
/// page includes that template (and the row's, once per row) rather than rendering it apart.
#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/pages/workouts_index.html")]
pub struct WorkoutsIndexPage {
    pub layout: Layout,
    pub listing: Listing<Workout>,
    pub form: WorkoutForm,
    pub errors: FieldErrors,
    pub action: String,
    pub method: &'static str,
    pub options: WorkoutFormOptions,
    pub row_id: String,
    pub form_id: String,
}

impl WorkoutsIndexPage {
    /// The page for `listing`, with `new_row` as its add form.
    pub fn new(
        layout: Layout,
        listing: Listing<Workout>,
        new_row: WorkoutFormRow,
    ) -> WorkoutsIndexPage {
        let WorkoutFormRow {
            form,
            errors,
            action,
            method,
            options,
            row_id,
            form_id,
        } = new_row;
        WorkoutsIndexPage {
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
