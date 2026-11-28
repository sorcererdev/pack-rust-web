//! Line charts drawn on the server as inline SVG: dated values scaled into a viewBox, with the
//! lowest and highest value as the y labels. No JavaScript; the line is `currentColor`.

use time::Date;

/// The space around the plot, inside the viewBox, where the labels go.
const MARGIN_LEFT: i64 = 56;
const MARGIN_TOP: i64 = 16;
const MARGIN_BOTTOM: i64 = 24;

/// A line through dated values, ready for a template: the plot is `width` by `height`, the
/// earliest date at the left edge and the latest at the right, the lowest value at the bottom
/// and the highest at the top.
///
/// Example: `LineChart::new(vec![(monday, 80.0), (friday, 82.5)], 640, 240)` draws its line from
/// `0,240` to `640,0`, labelled `80` and `82.5`.
#[derive(Debug, Clone, PartialEq)]
pub struct LineChart {
    pub width: u32,
    pub height: u32,
    /// The polyline's points, `x,y x,y …`; empty with fewer than 2 points.
    pub polyline: String,
    /// The lowest and highest value, as the y axis shows them.
    pub lowest: String,
    pub highest: String,
    /// The first and last date, as the x axis shows them.
    pub first: String,
    pub last: String,
}

impl LineChart {
    /// The chart of `points`, in any order (they are drawn by date).
    pub fn new(points: Vec<(Date, f64)>, width: u32, height: u32) -> LineChart {
        let mut points = points;
        points.sort_by_key(|(date, _)| *date);
        let polyline = if points.len() < 2 {
            String::new()
        } else {
            Scale::of(&points, width, height).polyline(&points)
        };
        let (lowest, highest) = value_range(&points);
        LineChart {
            width,
            height,
            polyline,
            lowest: number_label(lowest),
            highest: number_label(highest),
            first: points
                .first()
                .map(|(date, _)| date.to_string())
                .unwrap_or_default(),
            last: points
                .last()
                .map(|(date, _)| date.to_string())
                .unwrap_or_default(),
        }
    }

    /// Whether there is a line to draw: two points or more.
    pub fn has_line(&self) -> bool {
        !self.polyline.is_empty()
    }

    /// The SVG `viewBox`: the plot and the margins its labels sit in.
    pub fn view_box(&self) -> String {
        let width = i64::from(self.width) + MARGIN_LEFT + 8;
        let height = i64::from(self.height) + MARGIN_TOP + MARGIN_BOTTOM;
        format!("{} {} {width} {height}", -MARGIN_LEFT, -MARGIN_TOP)
    }

    /// Where the x labels' baseline is, below the plot.
    pub fn x_label_y(&self) -> u32 {
        self.height + 18
    }
}

/// How dates and values map onto the plot.
struct Scale {
    first_day: i64,
    days: f64,
    lowest: f64,
    spread: f64,
    width: f64,
    height: f64,
}

impl Scale {
    fn of(points: &[(Date, f64)], width: u32, height: u32) -> Scale {
        let first_day = points.first().map_or(0, |(date, _)| day_number(*date));
        let last_day = points.last().map_or(0, |(date, _)| day_number(*date));
        let (lowest, highest) = value_range(points);
        Scale {
            first_day,
            days: (last_day - first_day) as f64,
            lowest,
            spread: highest - lowest,
            width: f64::from(width),
            height: f64::from(height),
        }
    }

    fn polyline(&self, points: &[(Date, f64)]) -> String {
        points
            .iter()
            .map(|(date, value)| format!("{},{}", self.x(*date), self.y(*value)))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// All points on one day sit in the middle.
    fn x(&self, date: Date) -> f64 {
        if self.days == 0.0 {
            self.width / 2.0
        } else {
            (day_number(date) - self.first_day) as f64 / self.days * self.width
        }
    }

    /// A flat line sits in the middle.
    fn y(&self, value: f64) -> f64 {
        if self.spread == 0.0 {
            self.height / 2.0
        } else {
            self.height - (value - self.lowest) / self.spread * self.height
        }
    }
}

fn day_number(date: Date) -> i64 {
    i64::from(date.to_julian_day())
}

/// The lowest and highest value; `(0, 0)` with no points.
fn value_range(points: &[(Date, f64)]) -> (f64, f64) {
    let values = points.iter().map(|(_, value)| *value);
    let lowest = values.clone().fold(f64::INFINITY, f64::min);
    let highest = values.fold(f64::NEG_INFINITY, f64::max);
    if lowest.is_finite() {
        (lowest, highest)
    } else {
        (0.0, 0.0)
    }
}

/// `82.5`, `80`: at most one decimal.
fn number_label(value: f64) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    rounded.to_string()
}

#[cfg(test)]
#[path = "chart_test.rs"]
mod tests;
