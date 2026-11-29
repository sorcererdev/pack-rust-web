//! The hours trend chart: hours over time, as inline SVG.

use askama::Template;
use askama_web::WebTemplate;

use crate::shared::chart::LineChart;

/// A page that shows it has a `chart: LineChart` field and includes the template, or renders
/// this component on its own for htmx.
#[derive(Template, WebTemplate)]
#[template(path = "features/tasks/adapters/components/hours_trend.html")]
pub struct HoursTrend {
    pub chart: LineChart,
}

impl HoursTrend {
    /// The chart of `points` (a date and a value each), 640 by 240.
    pub fn new(points: Vec<(time::Date, f64)>) -> HoursTrend {
        HoursTrend {
            chart: LineChart::new(points, 640, 240),
        }
    }
}

#[cfg(test)]
#[path = "hours_trend_test.rs"]
mod tests;
