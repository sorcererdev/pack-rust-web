use super::*;

#[test]
fn a_fixed_clock_says_the_same_time_every_time() {
    let clock = FixedClock::default();

    assert_eq!(clock.now(), clock.now());
    assert_eq!(clock.now().year(), 2026);
}
