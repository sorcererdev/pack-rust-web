use super::*;
use time::macros::date;

#[test]
fn two_points_sit_at_the_corners_of_the_plot() {
    let chart = LineChart::new(
        vec![(date!(2026 - 11 - 20), 80.0), (date!(2026 - 11 - 27), 82.5)],
        640,
        240,
    );

    assert_eq!(chart.polyline, "0,240 640,0");
    assert!(chart.has_line());
}

#[test]
fn one_point_is_not_enough_for_a_line() {
    let chart = LineChart::new(vec![(date!(2026 - 11 - 27), 80.0)], 640, 240);

    assert!(!chart.has_line());
}

#[test]
fn the_y_labels_are_the_lowest_and_highest_values() {
    let chart = LineChart::new(
        vec![
            (date!(2026 - 11 - 27), 81.25),
            (date!(2026 - 11 - 20), 80.0),
            (date!(2026 - 11 - 24), 82.5),
        ],
        640,
        240,
    );

    assert_eq!(
        (chart.lowest.as_str(), chart.highest.as_str()),
        ("80", "82.5")
    );
    assert_eq!(
        (chart.first.as_str(), chart.last.as_str()),
        ("2026-11-20", "2026-11-27")
    );
}
