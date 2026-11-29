//! The Hours planned page.

use askama::Template;
use askama_web::WebTemplate;

use crate::shared::chart::LineChart;
use crate::shared::layout::Layout;

/// The hours planned over the next 30 days, as a line; `chart` is the name the included
/// `hours_trend.html` component reads.
#[derive(Template, WebTemplate)]
#[template(path = "features/tasks/adapters/pages/tasks_trend.html")]
pub struct TasksTrendPage {
    pub layout: Layout,
    pub chart: LineChart,
}
