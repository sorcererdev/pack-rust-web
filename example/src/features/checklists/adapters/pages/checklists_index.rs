//! The list of every checklist, each linking to its page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::checklists::domain::checklist::Checklist;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/checklists/adapters/pages/checklists_index.html")]
pub struct ChecklistsIndexPage {
    pub layout: Layout,
    /// Newest first.
    pub rows: Vec<Checklist>,
}
