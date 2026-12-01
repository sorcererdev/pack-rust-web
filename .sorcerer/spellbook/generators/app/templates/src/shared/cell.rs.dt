//! Stored values as a page shows them: `{{ crate::shared::cell::text(task.points) }}` in a cell
//! of a list or a line of a record's page. An empty optional value shows as nothing.

use time::macros::format_description;
use time::{Date, OffsetDateTime};

/// A value a table cell can show.
pub trait InCell {
    fn in_cell(&self) -> String;
}

/// `value` as its cell shows it.
///
/// Example: `text(&82.5)` is `82.5`, `text(&true)` is `Yes`, `text(&None::<i64>)` is empty.
pub fn text(value: &impl InCell) -> String {
    value.in_cell()
}

impl InCell for String {
    fn in_cell(&self) -> String {
        self.clone()
    }
}

impl InCell for i64 {
    fn in_cell(&self) -> String {
        self.to_string()
    }
}

impl InCell for f64 {
    fn in_cell(&self) -> String {
        self.to_string()
    }
}

impl InCell for bool {
    fn in_cell(&self) -> String {
        if *self { "Yes" } else { "No" }.to_string()
    }
}

/// `2026-11-27`.
impl InCell for Date {
    fn in_cell(&self) -> String {
        self.to_string()
    }
}

/// `2026-11-27 18:30`, in UTC (the forms read times as UTC too).
impl InCell for OffsetDateTime {
    fn in_cell(&self) -> String {
        self.format(format_description!("[year]-[month]-[day] [hour]:[minute]"))
            .unwrap_or_default()
    }
}

impl<T: InCell> InCell for Option<T> {
    fn in_cell(&self) -> String {
        self.as_ref().map(InCell::in_cell).unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "cell_test.rs"]
mod tests;
