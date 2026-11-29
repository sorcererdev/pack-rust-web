//! The project row component: one project as a table row, an htmx fragment,
//! never a whole page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::project_form::ProjectFormOptions;
use crate::features::projects::domain::project::Project;

/// The field is named like the index page's loop variable, so the page includes the same
/// template once per row.
#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/components/project_row.html")]
pub struct ProjectRow {
    pub project: Project,
    /// The form's choices, which name the rows its references point at.
    pub options: ProjectFormOptions,
}
