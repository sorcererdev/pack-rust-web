//! The Weight trend page.

use askama::Template;
use askama_web::WebTemplate;

use crate::shared::layout::Layout;

/// Add a field for each thing the template shows.
#[derive(Template, WebTemplate)]
#[template(path = "features/bodyweight/adapters/pages/bodyweight_trend.html")]
pub struct BodyweightTrendPage {
    pub layout: Layout,
}
