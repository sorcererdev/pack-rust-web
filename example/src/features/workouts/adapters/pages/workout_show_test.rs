use super::*;

#[test]
fn the_set_form_on_this_page_comes_back_here_with_its_workout() {
    let row = set_form_row(SetFormOptions::default(), "7", "/here/7");

    assert_eq!(row.action, "/sets");
    assert_eq!(row.form.workout_id, "7");
    assert_eq!(row.form.return_to, "/here/7");
}
