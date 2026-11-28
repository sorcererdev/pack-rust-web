use super::*;

#[test]
fn pages_count_from_one() {
    assert_eq!(PageNumber::new(0), PageNumber::first());
    assert_eq!(PageNumber::new(3).offset(50), 100);
    assert_eq!(PageQuery::default().page_number(), PageNumber::first());
}

#[test]
fn the_extra_row_says_a_next_page_exists() {
    let listing = Listing::of(vec!["a", "b", "c"], PageNumber::first(), 2);

    assert_eq!(listing.rows, ["a", "b"]);
    assert!(listing.has_next);
    assert!(!Listing::of(vec!["a"], PageNumber::first(), 2).has_next);
}
