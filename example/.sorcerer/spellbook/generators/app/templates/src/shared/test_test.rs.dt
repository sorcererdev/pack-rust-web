use super::*;

#[test]
fn every_named_part_of_a_path_becomes_its_own_id() {
    let path = fill_path("/projects/{id}/tasks/{task}");

    let parts: Vec<&str> = path.split('/').collect();
    assert_eq!((parts[1], parts[3]), ("projects", "tasks"));
    assert!(parts[2].parse::<uuid::Uuid>().is_ok(), "{path}");
    assert!(parts[4].parse::<uuid::Uuid>().is_ok(), "{path}");
    assert_ne!(parts[2], parts[4]);
}

#[test]
fn a_path_with_no_part_stays_as_it_is() {
    assert_eq!(fill_path("/projects"), "/projects");
}

#[test]
fn each_sample_number_and_day_is_new() {
    assert_ne!(sample_number(), sample_number());
    assert_ne!(sample_day(), sample_day());
    assert!(sample_day() < time::macros::date!(2026 - 11 - 27));
}
