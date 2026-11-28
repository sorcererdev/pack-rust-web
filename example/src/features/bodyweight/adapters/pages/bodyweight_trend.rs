//! The Weight trend page.

use askama::Template;
use askama_web::WebTemplate;

use crate::shared::chart::LineChart;
use crate::shared::layout::Layout;

/// The person's weight over the last 90 days, as a line; `chart` is the name the included
/// `weight_trend.html` component reads.
#[derive(Template, WebTemplate)]
#[template(path = "features/bodyweight/adapters/pages/bodyweight_trend.html")]
pub struct BodyweightTrendPage {
    pub layout: Layout,
    pub chart: LineChart,
}
