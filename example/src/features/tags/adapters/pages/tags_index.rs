//! The list of every tag, each linking to its page.

use askama::Template;
use askama_web::WebTemplate;

use crate::features::tags::domain::tag::Tag;
use crate::shared::layout::Layout;

#[derive(Template, WebTemplate)]
#[template(path = "features/tags/adapters/pages/tags_index.html")]
pub struct TagsIndexPage {
    pub layout: Layout,
    /// Newest first.
    pub rows: Vec<Tag>,
}
