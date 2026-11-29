//! The milestone row component: one milestone as a table row, an htmx fragment,
//! never a whole page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::projects::adapters::components::milestone_form::MilestoneFormOptions;
use crate::features::projects::domain::milestone::Milestone;

/// The field is named like the index page's loop variable, so the page includes the same
/// template once per row.
#[derive(Template, WebTemplate)]
#[template(path = "features/projects/adapters/components/milestone_row.html")]
pub struct MilestoneRow {
    pub milestone: Milestone,
    /// The form's choices, which name the rows its references point at.
    pub options: MilestoneFormOptions,
}
