//! The milestones page: the person's milestones, a page at a time, each row
//! linking to its own page, and a link to the page that adds one.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::milestone_form::MilestoneFormOptions;
use crate::features::projects::domain::milestone::Milestone;
use crate::shared::layout::Layout;
use crate::shared::paging::Listing;

#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/pages/milestones_index.html")]
pub struct MilestonesIndexPage {
    pub layout: Layout,
    pub listing: Listing<Milestone>,
    /// The form's choices, which name the rows a reference points at.
    pub options: MilestoneFormOptions,
}
