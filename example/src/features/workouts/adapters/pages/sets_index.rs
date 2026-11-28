//! The sets page: the person's sets, a page at a time, under the form
//! that adds one.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::workouts::adapters::components::set_form::SetForm;
use crate::features::workouts::adapters::components::set_form::SetFormOptions;
use crate::features::workouts::adapters::components::set_form::SetFormRow;
use crate::features::workouts::domain::set::Set;
use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;
use crate::shared::paging::Listing;

/// The page's fields after `listing` are the add form's, by the names its template uses: the
/// page includes that template (and the row's, once per row) rather than rendering it apart.
#[derive(Template, WebTemplate)]
#[template(path = "features/workouts/adapters/pages/sets_index.html")]
pub struct SetsIndexPage {
    pub layout: Layout,
    pub listing: Listing<Set>,
    pub form: SetForm,
    pub errors: FieldErrors,
    pub action: String,
    pub method: &'static str,
    pub options: SetFormOptions,
    pub row_id: String,
    pub form_id: String,
}

impl SetsIndexPage {
    /// The page for `listing`, with `new_row` as its add form.
    pub fn new(
        layout: Layout,
        listing: Listing<Set>,
        new_row: SetFormRow,
    ) -> SetsIndexPage {
        let SetFormRow {
            form,
            errors,
            action,
            method,
            options,
            row_id,
            form_id,
        } = new_row;
        SetsIndexPage {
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
