//! The projects page: the person's projects, a page at a time, under the form
//! that adds one.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::project_form::ProjectForm;
use crate::features::projects::adapters::components::project_form::ProjectFormOptions;
use crate::features::projects::adapters::components::project_form::ProjectFormRow;
use crate::features::projects::domain::project::Project;
use crate::shared::form::FieldErrors;
use crate::shared::layout::Layout;
use crate::shared::paging::Listing;

/// The page's fields after `listing` are the add form's, by the names its template uses: the
/// page includes that template (and the row's, once per row) rather than rendering it apart.
#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/pages/projects_index.html")]
pub struct ProjectsIndexPage {
    pub layout: Layout,
    pub listing: Listing<Project>,
    pub form: ProjectForm,
    pub errors: FieldErrors,
    pub action: String,
    pub method: &'static str,
    pub options: ProjectFormOptions,
    pub row_id: String,
    pub form_id: String,
}

impl ProjectsIndexPage {
    /// The page for `listing`, with `new_row` as its add form.
    pub fn new(
        layout: Layout,
        listing: Listing<Project>,
        new_row: ProjectFormRow,
    ) -> ProjectsIndexPage {
        let ProjectFormRow {
            form,
            errors,
            action,
            method,
            options,
            row_id,
            form_id,
        } = new_row;
        ProjectsIndexPage {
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
