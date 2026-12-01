//! The projects page: the person's projects, a page at a time, each row
//! linking to its own page, and a link to the page that adds one.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::project_form::ProjectFormOptions;
use crate::features::projects::domain::project::Project;
use crate::shared::layout::Layout;
use crate::shared::paging::Listing;

#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/pages/projects_index.html")]
pub struct ProjectsIndexPage {
    pub layout: Layout,
    pub listing: Listing<Project>,
    /// The form's choices, which name the rows a reference points at.
    pub options: ProjectFormOptions,
}
