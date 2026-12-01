//! The page that adds a milestone: the blank form, or the form a person sent with its
//! problems beside the fields.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::milestone_form::MilestoneFormView;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/pages/milestone_new.html")]
pub struct MilestoneNewPage {
    pub layout: Layout,
    pub form: MilestoneFormView,
}
