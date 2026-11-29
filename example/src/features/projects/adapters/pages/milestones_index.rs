//! The milestones page: the person's milestones, a page at a time, under the form
//! that adds one.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::milestone_form::MilestoneForm;
use crate::features::projects::adapters::components::milestone_form::MilestoneFormOptions;
use crate::features::projects::adapters::components::milestone_form::MilestoneFormRow;
use crate::features::projects::domain::milestone::Milestone;
use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;
use crate::shared::paging::Listing;

/// The page's fields after `listing` are the add form's, by the names its template uses: the
/// page includes that template (and the row's, once per row) rather than rendering it apart.
#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/pages/milestones_index.html")]
pub struct MilestonesIndexPage {
    pub layout: Layout,
    pub listing: Listing<Milestone>,
    pub form: MilestoneForm,
    pub errors: FieldErrors,
    pub action: String,
    pub method: &'static str,
    pub options: MilestoneFormOptions,
    pub row_id: String,
    pub form_id: String,
}

impl MilestonesIndexPage {
    /// The page for `listing`, with `new_row` as its add form.
    pub fn new(
        layout: Layout,
        listing: Listing<Milestone>,
        new_row: MilestoneFormRow,
    ) -> MilestonesIndexPage {
        let MilestoneFormRow {
            form,
            errors,
            action,
            method,
            options,
            row_id,
            form_id,
        } = new_row;
        MilestonesIndexPage {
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
