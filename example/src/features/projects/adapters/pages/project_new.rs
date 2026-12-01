//! The page that adds a project: the blank form, or the form a person sent with its
//! problems beside the fields.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::project_form::ProjectFormView;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/pages/project_new.html")]
pub struct ProjectNewPage {
    pub layout: Layout,
    pub form: ProjectFormView,
}
