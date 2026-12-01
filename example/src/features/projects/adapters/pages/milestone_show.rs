//! The page of one milestone: its fields, the link that edits it, and the button that
//! deletes it.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::milestone_form::MilestoneFormOptions;
use crate::features::projects::domain::milestone::Milestone;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/pages/milestone_show.html")]
pub struct MilestoneShowPage {
    pub layout: Layout,
    pub milestone: Milestone,
    /// The form's choices, which name the rows a reference points at.
    pub options: MilestoneFormOptions,
    /// Why the last try to delete it was refused, shown above the fields; none on a plain visit.
    pub problem: Option<&'static str>,
}
