use super::*;

#[test]
fn each_kind_reads_in_a_cell() {
    assert_eq!(text(&"Squat".to_string()), "Squat");
    assert_eq!(text(&5_i64), "5");
    assert_eq!(text(&82.5), "82.5");
    assert_eq!(text(&true), "Yes");
    assert_eq!(text(&time::macros::date!(2026 - 11 - 27)), "2026-11-27");
    assert_eq!(
        text(&time::macros::datetime!(2026-11-27 18:30 UTC)),
        "2026-11-27 18:30"
    );
    assert_eq!(text(&None::<i64>), "");
}
