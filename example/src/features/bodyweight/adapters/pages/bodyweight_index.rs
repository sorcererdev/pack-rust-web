//! The bodyweight page: the person's bodyweight, a page at a time, under the form
//! that adds one.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::bodyweight::adapters::components::weigh_in_form::WeighInForm;
use crate::features::bodyweight::adapters::components::weigh_in_form::WeighInFormOptions;
use crate::features::bodyweight::adapters::components::weigh_in_form::WeighInFormRow;
use crate::features::bodyweight::domain::weigh_in::WeighIn;
use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;
use crate::shared::paging::Listing;

/// The page's fields after `listing` are the add form's, by the names its template uses: the
/// page includes that template (and the row's, once per row) rather than rendering it apart.
#[derive(Template, WebTemplate)]
#[template(path = "features/bodyweight/adapters/pages/bodyweight_index.html")]
pub struct BodyweightIndexPage {
    pub layout: Layout,
    pub listing: Listing<WeighIn>,
    pub form: WeighInForm,
    pub errors: FieldErrors,
    pub action: String,
    pub method: &'static str,
    pub options: WeighInFormOptions,
    pub row_id: String,
    pub form_id: String,
}

impl BodyweightIndexPage {
    /// The page for `listing`, with `new_row` as its add form.
    pub fn new(
        layout: Layout,
        listing: Listing<WeighIn>,
        new_row: WeighInFormRow,
    ) -> BodyweightIndexPage {
        let WeighInFormRow {
            form,
            errors,
            action,
            method,
            options,
            row_id,
            form_id,
        } = new_row;
        BodyweightIndexPage {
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
