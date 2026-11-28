use super::*;
use time::macros::date;

#[test]
fn it_draws_a_line_or_says_why_not() {
    let drawn = WeightTrend::new(vec![
        (date!(2026 - 11 - 20), 80.0),
        (date!(2026 - 11 - 27), 82.5),
    ]);
    let one_point = WeightTrend::new(vec![(date!(2026 - 11 - 27), 80.0)]);

    assert!(drawn.render().unwrap().contains("<polyline"));
    assert!(one_point.render().unwrap().contains("Not enough data yet"));
}
