//! The page that edits a project: its form filled in, or the form a person sent with
//! its problems beside the fields.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::project_form::ProjectFormView;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/pages/project_edit.html")]
pub struct ProjectEditPage {
    pub layout: Layout,
    pub form: ProjectFormView,
}
